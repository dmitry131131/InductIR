use inductir_instrumentation::{Pass, PassManager};
use inkwell::{context::Context, memory_buffer::MemoryBuffer, module::Module};

#[test]
fn checks_the_selected_or_loaded_base_at_the_access() {
    let source = r#"
        %S = type { i32, i32 }

        define void @store(i1 %choose, %S** %slot, %S* %other) {
        entry:
            br i1 %choose, label %left, label %right
        left:
            %loaded = load %S*, %S** %slot
            br label %access
        right:
            br label %access
        access:
            %base = phi %S* [ %loaded, %left ], [ %other, %right ]
            %field = getelementptr inbounds %S, %S* %base, i32 0, i32 1
            %cast = bitcast i32* %field to i8*
            store i8 1, i8* %cast
            ret void
        }

        define i32 @read(%S** %slot, i1 %skip) {
        entry:
            %loaded = load %S*, %S** %slot
            %field = getelementptr inbounds %S, %S* %loaded, i32 0, i32 1
            br i1 %skip, label %end, label %read
        read:
            %value = load i32, i32* %field
            ret i32 %value
        end:
            ret i32 0
        }
    "#;

    let context = Context::create();
    let buffer = MemoryBuffer::create_from_memory_range_copy(source.as_bytes(), "test.ll");
    let input = context.create_module_from_ir(buffer).unwrap();
    let manager = PassManager::new(&[Pass::StructFieldNull]);
    let output = manager
        .run(input.write_bitcode_to_memory().as_slice())
        .unwrap();
    let buffer = MemoryBuffer::create_from_memory_range_copy(&output, "output.bc");
    let output_context = Context::create();
    let module = Module::parse_bitcode_from_buffer(&buffer, &output_context).unwrap();
    let ir = module.print_to_string().to_string();

    assert_eq!(
        ir.matches("call void @inductir.check.struct.base").count(),
        2
    );
    assert!(ir.contains("icmp eq %S* %base, null"));
    assert!(ir.contains("icmp eq %S* %loaded, null"));
    assert!(!ir.contains("icmp eq %S** %slot"));
    let read = module.get_function("read").unwrap();

    let read_block = read
        .get_basic_block_iter()
        .find(|block| block.get_name().to_bytes() == b"read")
        .unwrap();

    assert_eq!(
        read_block
            .get_first_instruction()
            .unwrap()
            .get_name()
            .unwrap()
            .to_bytes(),
        b"struct.base.null"
    );
}
