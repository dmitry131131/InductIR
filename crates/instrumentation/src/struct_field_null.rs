use anyhow::{Result, ensure};
use inkwell::AddressSpace;
use inkwell::llvm_sys::LLVMTypeKind;
use inkwell::llvm_sys::core::{
    LLVMGetConstOpcode, LLVMGetGEPSourceElementType, LLVMGetNumOperands, LLVMGetOperand,
    LLVMGetTypeKind, LLVMIsAConstantExpr, LLVMIsAConstantInt, LLVMIsInBounds, LLVMTypeOf,
};
use inkwell::module::{Linkage, Module};
use inkwell::values::{AsValueRef, BasicValueEnum, FunctionValue, InstructionOpcode, PointerValue};

// Walk casts and constant-index inbounds structure GEPs. In particular, a load,
// phi or select produces the pointer to check, even if its inputs are pointers.
fn struct_base(mut pointer: PointerValue<'_>) -> Option<PointerValue<'_>> {
    let mut found_struct = false;

    while pointer.get_type().get_address_space() == AddressSpace::default() {
        let value = pointer.as_value_ref();

        // LLVM uses the same operand layout for instructions and constant expressions.
        let opcode = if let Some(instruction) = pointer.as_instruction() {
            instruction.get_opcode()
        } else if unsafe { !LLVMIsAConstantExpr(value).is_null() } {
            InstructionOpcode::from(unsafe { LLVMGetConstOpcode(value) })
        } else {
            break;
        };

        match opcode {
            InstructionOpcode::BitCast => {}
            InstructionOpcode::GetElementPtr => {
                // These C API queries require a GEP. Check index values without
                // resolving the pointee of a load or crossing address spaces.
                let supported = unsafe {
                    LLVMIsInBounds(value) != 0
                        && LLVMGetTypeKind(LLVMGetGEPSourceElementType(value))
                            == LLVMTypeKind::LLVMStructTypeKind
                        && (1..LLVMGetNumOperands(value) as u32)
                            .all(|i| !LLVMIsAConstantInt(LLVMGetOperand(value, i)).is_null())
                };

                if !supported {
                    break;
                }

                found_struct = true;
            }
            _ => break,
        }

        // PointerValue requires a scalar pointer operand.
        let operand = unsafe { LLVMGetOperand(value, 0) };

        if unsafe { LLVMGetTypeKind(LLVMTypeOf(operand)) } != LLVMTypeKind::LLVMPointerTypeKind {
            break;
        }

        pointer = unsafe { PointerValue::new(operand) };
    }

    found_struct.then_some(pointer)
}

pub(super) fn run(module: &Module<'_>) -> Result<()> {
    let mut accesses = Vec::new();

    for function in module.get_functions() {
        for block in function.get_basic_block_iter() {
            for access in block.get_instructions() {
                let index = match access.get_opcode() {
                    InstructionOpcode::Load => 0,
                    InstructionOpcode::Store => 1,
                    _ => continue,
                };

                if let Some(BasicValueEnum::PointerValue(pointer)) = access
                    .get_operand(index)
                    .and_then(|operand| operand.value())
                    && let Some(base) = struct_base(pointer)
                {
                    accesses.push((access, base));
                }
            }
        }
    }

    if accesses.is_empty() {
        return Ok(());
    }

    let guard = create_guard(module)?;
    let builder = module.get_context().create_builder();

    for (access, base) in accesses {
        builder.position_before(&access);
        let is_null = builder.build_is_null(base, "struct.base.null")?;
        builder.build_call(guard, &[is_null.into()], "")?;
    }

    Ok(())
}

fn create_guard<'ctx>(module: &Module<'ctx>) -> Result<FunctionValue<'ctx>> {
    let context = module.get_context();
    let void = context.void_type();
    let error_type = void.fn_type(&[], false);

    let error = module
        .get_function("verifier.error")
        .unwrap_or_else(|| module.add_function("verifier.error", error_type, None));

    ensure!(
        error.get_type() == error_type
            && error.get_name().to_bytes() == b"verifier.error"
            && error.count_basic_blocks() == 0
            && error.get_call_conventions() == 0,
        "Expected a declaration of void verifier.error() with the C calling convention"
    );

    let guard = module.add_function(
        "inductir.check.struct.base",
        void.fn_type(&[context.bool_type().into()], false),
        Some(Linkage::Internal),
    );

    let entry = context.append_basic_block(guard, "entry");
    let fail = context.append_basic_block(guard, "null");
    let valid = context.append_basic_block(guard, "valid");
    let builder = context.create_builder();
    let is_null = guard.get_first_param().unwrap().into_int_value();
    builder.position_at_end(entry);
    builder.build_conditional_branch(is_null, fail, valid)?;
    builder.position_at_end(fail);
    builder.build_call(error, &[], "")?;
    builder.build_unreachable()?;
    builder.position_at_end(valid);
    builder.build_return(None)?;
    Ok(guard)
}
