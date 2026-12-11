(set-info :original "normalized.bc")
(set-info :authors "SeaHorn v.14.0.0-rc0")
(declare-rel verifier.error (Bool Bool Bool ))
(declare-rel base64_init_encodestate@entry ((Array Int Int) (Array Int Int) Int ))
(declare-rel base64_init_encodestate@entry.split ((Array Int Int) (Array Int Int) (Array Int Int) Int ))
(declare-rel base64_init_encodestate (Bool Bool Bool (Array Int Int) (Array Int Int) (Array Int Int) Int ))
(declare-rel base64_encode_value@entry ((Array Int Int) Int Int ))
(declare-rel base64_encode_value@if.end ((Array Int Int) Int Int ))
(declare-rel base64_encode_value@return ((Array Int Int) Int Int Int ))
(declare-rel base64_encode_value@return.split ((Array Int Int) Int Int Int ))
(declare-rel base64_encode_value (Bool Bool Bool (Array Int Int) Int Int Int ))
(declare-rel base64_encode_block@entry (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@NodeBlock (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int Int Int ))
(declare-rel base64_encode_block@NodeBlock3 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int Int Int ))
(declare-rel base64_encode_block@LeafBlock1 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int Int Int ))
(declare-rel base64_encode_block@LeafBlock (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int Int Int ))
(declare-rel base64_encode_block@sw.bb (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int (Array Int Int) Int Int Int (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@if.then (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int (Array Int Int) Int Int Int (Array Int Int) Int Int ))
(declare-rel base64_encode_block@if.end (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int (Array Int Int) Int Int (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@sw.bb10 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@if.then13 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int (Array Int Int) Int Int ))
(declare-rel base64_encode_block@if.end20 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@sw.bb33 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@if.then36 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int (Array Int Int) Int Int ))
(declare-rel base64_encode_block@if.end43 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@if.then62 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int (Array Int Int) Int (Array Int Int) Int Int Int ))
(declare-rel base64_encode_block@if.end65 (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) (Array Int Int) Int Int Int Int Int Int ))
(declare-rel base64_encode_block@NewDefault (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int ))
(declare-rel base64_encode_block@return (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int ))
(declare-rel base64_encode_block@return.split (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int ))
(declare-rel base64_encode_block (Bool Bool Bool (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int Int Int ))
(declare-rel base64_encode_blockend@entry (Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int ))
(declare-rel base64_encode_blockend@LeafBlock1 (Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int ))
(declare-rel base64_encode_blockend@LeafBlock (Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int ))
(declare-rel base64_encode_blockend@sw.bb (Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int ))
(declare-rel base64_encode_blockend@sw.bb3 (Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int ))
(declare-rel base64_encode_blockend@sw.epilog (Int (Array Int Int) (Array Int Int) (Array Int Int) Int (Array Int Int) Int Int ))
(declare-rel base64_encode_blockend@sw.epilog.split (Int (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int ))
(declare-rel base64_encode_blockend (Bool Bool Bool (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) (Array Int Int) Int Int Int Int ))
(declare-rel main@entry ((Array Int Int) ))
(declare-rel main@for.cond.i (Int Int Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int Int Int Int ))
(declare-rel main@for.body.i (Int Int Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int Int Int Int ))
(declare-rel main@for.end.i (Int Int (Array Int Int) (Array Int Int) (Array Int Int) Int Int (Array Int Int) Int Int Int Int Int ))
(declare-rel main@lor.rhs.i ())
(declare-rel main@verifier.error ())
(declare-rel main@verifier.error.split ())
(declare-var base64_init_encodestate@%sm3_0 (Array Int Int) )
(declare-var base64_init_encodestate@%step_0 Int )
(declare-var base64_init_encodestate@%state_in_0 Int )
(declare-var base64_init_encodestate@%sm_0 (Array Int Int) )
(declare-var base64_init_encodestate@%result_0 Int )
(declare-var base64_init_encodestate@%sm1_0 (Array Int Int) )
(declare-var base64_init_encodestate@%stepcount_0 Int )
(declare-var base64_init_encodestate@%sm4_0 (Array Int Int) )
(declare-var base64_init_encodestate@%sm2_0 (Array Int Int) )
(declare-var base64_encode_value@%idxprom_0 Int )
(declare-var base64_encode_value@%arrayidx_0 Int )
(declare-var @.str_0 Int )
(declare-var base64_encode_value@%cmp_0 Bool )
(declare-var base64_encode_value@%sm_0 (Array Int Int) )
(declare-var base64_encode_value@%value_in_0 Int )
(declare-var base64_encode_value@%retval.0_0 Int )
(declare-var base64_encode_value@%_0_0 Int )
(declare-var base64_encode_block@%result2_0 Int )
(declare-var base64_encode_block@%sm_0 (Array Int Int) )
(declare-var base64_encode_block@%step3_0 Int )
(declare-var base64_encode_block@%sub.ptr.lhs.cast_0 Int )
(declare-var base64_encode_block@%sub.ptr.rhs.cast_0 Int )
(declare-var base64_encode_block@%result14_0 Int )
(declare-var base64_encode_block@%sm3_0 (Array Int Int) )
(declare-var base64_encode_block@%step15_0 Int )
(declare-var base64_encode_block@%sub.ptr.lhs.cast16_0 Int )
(declare-var base64_encode_block@%sub.ptr.rhs.cast17_0 Int )
(declare-var base64_encode_block@%result37_0 Int )
(declare-var base64_encode_block@%sm6_0 (Array Int Int) )
(declare-var base64_encode_block@%step38_0 Int )
(declare-var base64_encode_block@%sub.ptr.lhs.cast39_0 Int )
(declare-var base64_encode_block@%sub.ptr.rhs.cast40_0 Int )
(declare-var base64_encode_block@%stepcount64_0 Int )
(declare-var base64_encode_block@%_10_0 Int )
(declare-var base64_encode_block@%_11_0 Int )
(declare-var base64_encode_block@%or49_0 Int )
(declare-var base64_encode_block@%call51_0 Int )
(declare-var base64_encode_block@%incdec.ptr52_0 Int )
(declare-var base64_encode_block@%sm8_0 (Array Int Int) )
(declare-var base64_encode_block@%call57_0 Int )
(declare-var base64_encode_block@%stepcount_0 Int )
(declare-var base64_encode_block@%_13_0 Int )
(declare-var base64_encode_block@%inc_0 Int )
(declare-var base64_encode_block@%cmp60_0 Bool )
(declare-var base64_encode_block@%cmp34_0 Bool )
(declare-var base64_encode_block@%_6_0 Int )
(declare-var base64_encode_block@%_7_0 Int )
(declare-var base64_encode_block@%or_0 Int )
(declare-var base64_encode_block@%call27_0 Int )
(declare-var base64_encode_block@%_8_0 Int )
(declare-var base64_encode_block@%cmp11_0 Bool )
(declare-var base64_encode_block@%_2_0 Int )
(declare-var base64_encode_block@%_3_0 Int )
(declare-var base64_encode_block@%call_0 Int )
(declare-var base64_encode_block@%_4_0 Int )
(declare-var base64_encode_block@%cmp_0 Bool )
(declare-var base64_encode_block@%SwitchLeaf_0 Bool )
(declare-var base64_encode_block@%SwitchLeaf2_0 Bool )
(declare-var base64_encode_block@%Pivot_0 Bool )
(declare-var base64_encode_block@%idx.ext_0 Int )
(declare-var base64_encode_block@%length_in_0 Int )
(declare-var base64_encode_block@%result1_0 Int )
(declare-var base64_encode_block@%step_0 Int )
(declare-var base64_encode_block@%Pivot10_0 Bool )
(declare-var base64_encode_block@%sm13_0 (Array Int Int) )
(declare-var base64_encode_block@%sm14_0 (Array Int Int) )
(declare-var base64_encode_block@%sm15_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.14.4_0 (Array Int Int) )
(declare-var base64_encode_block@%sm16_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.0.4_0 (Array Int Int) )
(declare-var base64_encode_block@%plaintext_in_0 Int )
(declare-var base64_encode_block@%code_out_0 Int )
(declare-var base64_encode_block@%state_in_0 Int )
(declare-var base64_encode_block@%retval.0_0 Int )
(declare-var base64_encode_block@%add.ptr_0 Int )
(declare-var base64_encode_block@%_0_0 Int )
(declare-var base64_encode_block@%_1_0 Int )
(declare-var base64_encode_block@%shadow.mem.14.1_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.0.1_0 (Array Int Int) )
(declare-var base64_encode_block@%plainchar.1_0 Int )
(declare-var base64_encode_block@%codechar.1_0 Int )
(declare-var base64_encode_block@%result.1_0 Int )
(declare-var base64_encode_block@%shadow.mem.14.2_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.0.2_0 (Array Int Int) )
(declare-var base64_encode_block@%plainchar.2_0 Int )
(declare-var base64_encode_block@%codechar.2_0 Int )
(declare-var base64_encode_block@%result.2_0 Int )
(declare-var base64_encode_block@%shadow.mem.14.0_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.0.0_0 (Array Int Int) )
(declare-var base64_encode_block@%plainchar.0_0 Int )
(declare-var base64_encode_block@%codechar.0_0 Int )
(declare-var base64_encode_block@%result.0_0 Int )
(declare-var base64_encode_block@%retval.0.in_0 Int )
(declare-var base64_encode_block@%sm1_0 (Array Int Int) )
(declare-var base64_encode_block@%sub.ptr.sub_0 Int )
(declare-var base64_encode_block@%incdec.ptr_0 Int )
(declare-var base64_encode_block@%incdec.ptr6_0 Int )
(declare-var base64_encode_block@%sm2_0 (Array Int Int) )
(declare-var base64_encode_block@%_5_0 Int )
(declare-var base64_encode_block@%sm4_0 (Array Int Int) )
(declare-var base64_encode_block@%sub.ptr.sub18_0 Int )
(declare-var base64_encode_block@%incdec.ptr21_0 Int )
(declare-var base64_encode_block@%incdec.ptr28_0 Int )
(declare-var base64_encode_block@%sm5_0 (Array Int Int) )
(declare-var base64_encode_block@%_9_0 Int )
(declare-var base64_encode_block@%sm7_0 (Array Int Int) )
(declare-var base64_encode_block@%sub.ptr.sub41_0 Int )
(declare-var base64_encode_block@%incdec.ptr44_0 Int )
(declare-var base64_encode_block@%_12_0 Int )
(declare-var base64_encode_block@%incdec.ptr58_0 Int )
(declare-var base64_encode_block@%sm9_0 (Array Int Int) )
(declare-var base64_encode_block@%sm10_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.14.3_0 (Array Int Int) )
(declare-var base64_encode_block@%shadow.mem.0.3_0 (Array Int Int) )
(declare-var base64_encode_block@%codechar.3_0 Int )
(declare-var base64_encode_block@%incdec.ptr63_0 Int )
(declare-var base64_encode_block@%sm11_0 (Array Int Int) )
(declare-var base64_encode_block@%sm12_0 (Array Int Int) )
(declare-var base64_encode_blockend@%incdec.ptr9_0 Int )
(declare-var base64_encode_blockend@%sub.ptr.lhs.cast_0 Int )
(declare-var base64_encode_blockend@%sub.ptr.rhs.cast_0 Int )
(declare-var base64_encode_blockend@%sub.ptr.sub_0 Int )
(declare-var base64_encode_blockend@%result_0 Int )
(declare-var base64_encode_blockend@%_1_0 Int )
(declare-var base64_encode_blockend@%call_0 Int )
(declare-var base64_encode_blockend@%incdec.ptr_0 Int )
(declare-var base64_encode_blockend@%sm_0 (Array Int Int) )
(declare-var base64_encode_blockend@%incdec.ptr1_0 Int )
(declare-var base64_encode_blockend@%sm1_0 (Array Int Int) )
(declare-var base64_encode_blockend@%SwitchLeaf_0 Bool )
(declare-var base64_encode_blockend@%result4_0 Int )
(declare-var base64_encode_blockend@%_2_0 Int )
(declare-var base64_encode_blockend@%call5_0 Int )
(declare-var base64_encode_blockend@%incdec.ptr6_0 Int )
(declare-var base64_encode_blockend@%sm3_0 (Array Int Int) )
(declare-var base64_encode_blockend@%SwitchLeaf2_0 Bool )
(declare-var base64_encode_blockend@%step_0 Int )
(declare-var base64_encode_blockend@%Pivot_0 Bool )
(declare-var base64_encode_blockend@%sm6_0 (Array Int Int) )
(declare-var base64_encode_blockend@%sm7_0 (Array Int Int) )
(declare-var base64_encode_blockend@%sm5_0 (Array Int Int) )
(declare-var base64_encode_blockend@%sm8_0 (Array Int Int) )
(declare-var base64_encode_blockend@%code_out_0 Int )
(declare-var base64_encode_blockend@%state_in_0 Int )
(declare-var base64_encode_blockend@%conv_0 Int )
(declare-var base64_encode_blockend@%_0_0 Int )
(declare-var base64_encode_blockend@%shadow.mem.14.0_0 (Array Int Int) )
(declare-var base64_encode_blockend@%codechar.0_0 Int )
(declare-var base64_encode_blockend@%incdec.ptr2_0 Int )
(declare-var base64_encode_blockend@%sm2_0 (Array Int Int) )
(declare-var base64_encode_blockend@%incdec.ptr7_0 Int )
(declare-var base64_encode_blockend@%sm4_0 (Array Int Int) )
(declare-var main@%call20.i_0 Int )
(declare-var main@%conv.i_0 Int )
(declare-var main@%idxprom.i_0 Int )
(declare-var main@%arrayidx.i_0 Int )
(declare-var main@%sh_0 (Array Int Int) )
(declare-var main@%arraydecay.i_0 Int )
(declare-var main@%arraydecay21.i_0 Int )
(declare-var main@%sh2_0 (Array Int Int) )
(declare-var main@%sh3_0 (Array Int Int) )
(declare-var main@%sh4_0 (Array Int Int) )
(declare-var main@%call22.i_0 Int )
(declare-var main@%idx.ext.i_0 Int )
(declare-var main@%add.ptr.i_0 Int )
(declare-var main@%sub.i_0 Int )
(declare-var main@%idx.ext25.i_0 Int )
(declare-var main@%add.ptr26.i_0 Int )
(declare-var main@%sh5_0 (Array Int Int) )
(declare-var main@%sh6_0 (Array Int Int) )
(declare-var main@%sh7_0 (Array Int Int) )
(declare-var main@%call27.i_0 Int )
(declare-var main@%idx.ext29.i_0 Int )
(declare-var main@%add.ptr30.i_0 Int )
(declare-var main@%idx.ext31.i_0 Int )
(declare-var main@%add.ptr32.i_0 Int )
(declare-var main@%sh8_0 (Array Int Int) )
(declare-var main@%sh9_0 (Array Int Int) )
(declare-var main@%call33.i_0 Int )
(declare-var main@%add34.i_0 Int )
(declare-var main@%add35.i_0 Int )
(declare-var main@%mul36.i_0 Int )
(declare-var main@%mul37.i_0 Int )
(declare-var main@%add38.i_0 Int )
(declare-var main@%tobool.not.i_0 Bool )
(declare-var main@%cond.i_0 Int )
(declare-var main@%add39.i_0 Int )
(declare-var main@%add40.i_0 Int )
(declare-var main@%cmp41.i_0 Bool )
(declare-var main@%cmp19.i_0 Bool )
(declare-var main@%sm10_0 (Array Int Int) )
(declare-var main@%_0_0 Int )
(declare-var main@%_1_0 Int )
(declare-var main@%_2_0 Int )
(declare-var main@%cmp.i_0 Bool )
(declare-var main@%cmp4.i_0 Bool )
(declare-var main@%_3_0 Bool )
(declare-var main@%cmp5.i_0 Bool )
(declare-var main@%cmp7.i_0 Bool )
(declare-var main@%_4_0 Bool )
(declare-var main@%cmp9.i_0 Bool )
(declare-var main@%cmp11.i_0 Bool )
(declare-var main@%_5_0 Bool )
(declare-var main@%mul.i_0 Int )
(declare-var main@%mul13.i_0 Int )
(declare-var main@%add.i_0 Int )
(declare-var main@%cmp15.i_0 Bool )
(declare-var main@%cmp17.i_0 Bool )
(declare-var main@%_6_0 Bool )
(declare-var main@%sm11_0 (Array Int Int) )
(declare-var main@%sm12_0 (Array Int Int) )
(declare-var main@%sm13_0 (Array Int Int) )
(declare-var main@%sm_0 (Array Int Int) )
(declare-var main@%input.i_0 Int )
(declare-var main@%output.i_0 Int )
(declare-var main@%state.i_0 Int )
(declare-var main@%call.i_0 Int )
(declare-var main@%call1.i_0 Int )
(declare-var main@%call2.i_0 Int )
(declare-var main@%call3.i_0 Int )
(declare-var main@%add14.i_0 Int )
(declare-var main@%shadow.mem.13.0_0 (Array Int Int) )
(declare-var main@%i.0.i_0 Int )
(declare-var main@%sm1_0 (Array Int Int) )
(declare-var main@%inc.i_0 Int )
(declare-var main@%shadow.mem.13.0_1 (Array Int Int) )
(declare-var main@%i.0.i_1 Int )
(rule (verifier.error false false false))
(rule (verifier.error false true true))
(rule (verifier.error true false true))
(rule (verifier.error true true true))
(rule (base64_init_encodestate
  true
  true
  true
  base64_init_encodestate@%sm3_0
  base64_init_encodestate@%sm4_0
  base64_init_encodestate@%sm2_0
  base64_init_encodestate@%state_in_0))
(rule (base64_init_encodestate
  false
  true
  true
  base64_init_encodestate@%sm3_0
  base64_init_encodestate@%sm4_0
  base64_init_encodestate@%sm2_0
  base64_init_encodestate@%state_in_0))
(rule (base64_init_encodestate
  false
  false
  false
  base64_init_encodestate@%sm3_0
  base64_init_encodestate@%sm4_0
  base64_init_encodestate@%sm2_0
  base64_init_encodestate@%state_in_0))
(rule (base64_init_encodestate@entry
  base64_init_encodestate@%sm3_0
  base64_init_encodestate@%sm4_0
  base64_init_encodestate@%state_in_0))
(rule (let ((a!1 (= base64_init_encodestate@%step_0
              (+ (+ base64_init_encodestate@%state_in_0 (* 0 12)) 0)))
      (a!2 (= base64_init_encodestate@%result_0
              (+ (+ base64_init_encodestate@%state_in_0 (* 0 12)) 4)))
      (a!3 (= base64_init_encodestate@%stepcount_0
              (+ (+ base64_init_encodestate@%state_in_0 (* 0 12)) 8))))
  (=> (and (base64_init_encodestate@entry
             base64_init_encodestate@%sm3_0
             base64_init_encodestate@%sm4_0
             base64_init_encodestate@%state_in_0)
           true
           a!1
           (or (<= base64_init_encodestate@%state_in_0 0)
               (> base64_init_encodestate@%step_0 0))
           (= base64_init_encodestate@%sm_0
              (store base64_init_encodestate@%sm4_0
                     base64_init_encodestate@%step_0
                     0))
           a!2
           (or (<= base64_init_encodestate@%state_in_0 0)
               (> base64_init_encodestate@%result_0 0))
           (> base64_init_encodestate@%state_in_0 0)
           (= base64_init_encodestate@%sm1_0
              (store base64_init_encodestate@%sm_0
                     base64_init_encodestate@%result_0
                     0))
           a!3
           (or (<= base64_init_encodestate@%state_in_0 0)
               (> base64_init_encodestate@%stepcount_0 0))
           (> base64_init_encodestate@%state_in_0 0)
           (= base64_init_encodestate@%sm2_0
              (store base64_init_encodestate@%sm1_0
                     base64_init_encodestate@%stepcount_0
                     0)))
      (base64_init_encodestate@entry.split
        base64_init_encodestate@%sm3_0
        base64_init_encodestate@%sm4_0
        base64_init_encodestate@%sm2_0
        base64_init_encodestate@%state_in_0))))
(rule (=> (base64_init_encodestate@entry.split
      base64_init_encodestate@%sm3_0
      base64_init_encodestate@%sm4_0
      base64_init_encodestate@%sm2_0
      base64_init_encodestate@%state_in_0)
    (base64_init_encodestate
      true
      false
      false
      base64_init_encodestate@%sm3_0
      base64_init_encodestate@%sm4_0
      base64_init_encodestate@%sm2_0
      base64_init_encodestate@%state_in_0)))
(rule (base64_encode_value
  true
  true
  true
  base64_encode_value@%sm_0
  base64_encode_value@%value_in_0
  @.str_0
  base64_encode_value@%retval.0_0))
(rule (base64_encode_value
  false
  true
  true
  base64_encode_value@%sm_0
  base64_encode_value@%value_in_0
  @.str_0
  base64_encode_value@%retval.0_0))
(rule (base64_encode_value
  false
  false
  false
  base64_encode_value@%sm_0
  base64_encode_value@%value_in_0
  @.str_0
  base64_encode_value@%retval.0_0))
(rule (base64_encode_value@entry
  base64_encode_value@%sm_0
  base64_encode_value@%value_in_0
  @.str_0))
(rule (=> (and (base64_encode_value@entry
           base64_encode_value@%sm_0
           base64_encode_value@%value_in_0
           @.str_0)
         true
         (= base64_encode_value@%cmp_0 (> base64_encode_value@%value_in_0 63))
         base64_encode_value@%cmp_0
         (= base64_encode_value@%retval.0_0 61))
    (base64_encode_value@return
      base64_encode_value@%sm_0
      base64_encode_value@%retval.0_0
      base64_encode_value@%value_in_0
      @.str_0)))
(rule (=> (and (base64_encode_value@entry
           base64_encode_value@%sm_0
           base64_encode_value@%value_in_0
           @.str_0)
         true
         (= base64_encode_value@%cmp_0 (> base64_encode_value@%value_in_0 63))
         (not base64_encode_value@%cmp_0))
    (base64_encode_value@if.end
      base64_encode_value@%sm_0
      base64_encode_value@%value_in_0
      @.str_0)))
(rule (let ((a!1 (and (base64_encode_value@if.end
                  base64_encode_value@%sm_0
                  base64_encode_value@%value_in_0
                  @.str_0)
                true
                (= base64_encode_value@%idxprom_0
                   base64_encode_value@%value_in_0)
                (= base64_encode_value@%arrayidx_0
                   (+ @.str_0 (* 0 65) (* base64_encode_value@%idxprom_0 1)))
                (> @.str_0 0)
                (= base64_encode_value@%_0_0
                   (select base64_encode_value@%sm_0
                           base64_encode_value@%arrayidx_0))
                (= base64_encode_value@%retval.0_0 base64_encode_value@%_0_0))))
  (=> a!1
      (base64_encode_value@return
        base64_encode_value@%sm_0
        base64_encode_value@%retval.0_0
        base64_encode_value@%value_in_0
        @.str_0))))
(rule (=> (base64_encode_value@return
      base64_encode_value@%sm_0
      base64_encode_value@%retval.0_0
      base64_encode_value@%value_in_0
      @.str_0)
    (base64_encode_value@return.split
      base64_encode_value@%sm_0
      base64_encode_value@%retval.0_0
      base64_encode_value@%value_in_0
      @.str_0)))
(rule (=> (base64_encode_value@return.split
      base64_encode_value@%sm_0
      base64_encode_value@%retval.0_0
      base64_encode_value@%value_in_0
      @.str_0)
    (base64_encode_value
      true
      false
      false
      base64_encode_value@%sm_0
      base64_encode_value@%value_in_0
      @.str_0
      base64_encode_value@%retval.0_0)))
(rule (base64_encode_block
  true
  true
  true
  base64_encode_block@%sm13_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm15_0
  base64_encode_block@%shadow.mem.14.4_0
  base64_encode_block@%sm16_0
  base64_encode_block@%shadow.mem.0.4_0
  base64_encode_block@%plaintext_in_0
  base64_encode_block@%length_in_0
  base64_encode_block@%code_out_0
  base64_encode_block@%state_in_0
  @.str_0
  base64_encode_block@%retval.0_0))
(rule (base64_encode_block
  false
  true
  true
  base64_encode_block@%sm13_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm15_0
  base64_encode_block@%shadow.mem.14.4_0
  base64_encode_block@%sm16_0
  base64_encode_block@%shadow.mem.0.4_0
  base64_encode_block@%plaintext_in_0
  base64_encode_block@%length_in_0
  base64_encode_block@%code_out_0
  base64_encode_block@%state_in_0
  @.str_0
  base64_encode_block@%retval.0_0))
(rule (base64_encode_block
  false
  false
  false
  base64_encode_block@%sm13_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm15_0
  base64_encode_block@%shadow.mem.14.4_0
  base64_encode_block@%sm16_0
  base64_encode_block@%shadow.mem.0.4_0
  base64_encode_block@%plaintext_in_0
  base64_encode_block@%length_in_0
  base64_encode_block@%code_out_0
  base64_encode_block@%state_in_0
  @.str_0
  base64_encode_block@%retval.0_0))
(rule (base64_encode_block@entry
  @.str_0
  base64_encode_block@%sm13_0
  base64_encode_block@%sm14_0
  base64_encode_block@%sm15_0
  base64_encode_block@%sm16_0
  base64_encode_block@%state_in_0
  base64_encode_block@%code_out_0
  base64_encode_block@%plaintext_in_0
  base64_encode_block@%length_in_0))
(rule (let ((a!1 (= base64_encode_block@%result1_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 4)))
      (a!2 (= base64_encode_block@%step_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 0))))
(let ((a!3 (and (base64_encode_block@entry
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%idx.ext_0
                   base64_encode_block@%length_in_0)
                (= base64_encode_block@%add.ptr_0
                   (+ base64_encode_block@%plaintext_in_0
                      (* base64_encode_block@%idx.ext_0 1)))
                a!1
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%result1_0 0))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%_0_0
                   (select base64_encode_block@%sm16_0
                           base64_encode_block@%result1_0))
                a!2
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%step_0 0))
                (= base64_encode_block@%_1_0
                   (select base64_encode_block@%sm16_0
                           base64_encode_block@%step_0))
                (= base64_encode_block@%Pivot10_0
                   (< base64_encode_block@%_1_0 1))
                base64_encode_block@%Pivot10_0)))
  (=> a!3
      (base64_encode_block@LeafBlock
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%_1_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%_0_0
        base64_encode_block@%length_in_0)))))
(rule (let ((a!1 (= base64_encode_block@%result1_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 4)))
      (a!2 (= base64_encode_block@%step_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 0))))
(let ((a!3 (and (base64_encode_block@entry
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%idx.ext_0
                   base64_encode_block@%length_in_0)
                (= base64_encode_block@%add.ptr_0
                   (+ base64_encode_block@%plaintext_in_0
                      (* base64_encode_block@%idx.ext_0 1)))
                a!1
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%result1_0 0))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%_0_0
                   (select base64_encode_block@%sm16_0
                           base64_encode_block@%result1_0))
                a!2
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%step_0 0))
                (= base64_encode_block@%_1_0
                   (select base64_encode_block@%sm16_0
                           base64_encode_block@%step_0))
                (= base64_encode_block@%Pivot10_0
                   (< base64_encode_block@%_1_0 1))
                (not base64_encode_block@%Pivot10_0))))
  (=> a!3
      (base64_encode_block@NodeBlock
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%_1_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%_0_0
        base64_encode_block@%length_in_0)))))
(rule (=> (base64_encode_block@NodeBlock
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%_1_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%_0_0
      base64_encode_block@%length_in_0)
    (base64_encode_block@NodeBlock3
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%_1_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%_0_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@NodeBlock3
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%_1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%_0_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%Pivot_0 (< base64_encode_block@%_1_0 2))
         base64_encode_block@%Pivot_0
         (= base64_encode_block@%shadow.mem.14.1_0 base64_encode_block@%sm15_0)
         (= base64_encode_block@%shadow.mem.0.1_0 base64_encode_block@%sm16_0)
         (= base64_encode_block@%plainchar.1_0
            base64_encode_block@%plaintext_in_0)
         (= base64_encode_block@%codechar.1_0 base64_encode_block@%code_out_0)
         (= base64_encode_block@%result.1_0 base64_encode_block@%_0_0))
    (base64_encode_block@sw.bb10
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.0.1_0
      base64_encode_block@%result.1_0
      base64_encode_block@%codechar.1_0
      base64_encode_block@%shadow.mem.14.1_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plainchar.1_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@NodeBlock3
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%_1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%_0_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%Pivot_0 (< base64_encode_block@%_1_0 2))
         (not base64_encode_block@%Pivot_0))
    (base64_encode_block@LeafBlock1
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%_1_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%_0_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@LeafBlock1
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%_1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%_0_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%SwitchLeaf2_0 (= base64_encode_block@%_1_0 2))
         base64_encode_block@%SwitchLeaf2_0
         (= base64_encode_block@%shadow.mem.14.2_0 base64_encode_block@%sm15_0)
         (= base64_encode_block@%shadow.mem.0.2_0 base64_encode_block@%sm16_0)
         (= base64_encode_block@%plainchar.2_0
            base64_encode_block@%plaintext_in_0)
         (= base64_encode_block@%codechar.2_0 base64_encode_block@%code_out_0)
         (= base64_encode_block@%result.2_0 base64_encode_block@%_0_0))
    (base64_encode_block@sw.bb33
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.0.2_0
      base64_encode_block@%result.2_0
      base64_encode_block@%codechar.2_0
      base64_encode_block@%shadow.mem.14.2_0
      base64_encode_block@%plainchar.2_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@LeafBlock1
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%_1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%_0_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%SwitchLeaf2_0 (= base64_encode_block@%_1_0 2))
         (not base64_encode_block@%SwitchLeaf2_0))
    (base64_encode_block@NewDefault
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@LeafBlock
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%_1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%_0_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%SwitchLeaf_0 (= base64_encode_block@%_1_0 0))
         base64_encode_block@%SwitchLeaf_0
         (= base64_encode_block@%shadow.mem.14.0_0 base64_encode_block@%sm15_0)
         (= base64_encode_block@%shadow.mem.0.0_0 base64_encode_block@%sm16_0)
         (= base64_encode_block@%plainchar.0_0
            base64_encode_block@%plaintext_in_0)
         (= base64_encode_block@%codechar.0_0 base64_encode_block@%code_out_0)
         (= base64_encode_block@%result.0_0 base64_encode_block@%_0_0))
    (base64_encode_block@sw.bb
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%shadow.mem.0.0_0
      base64_encode_block@%result.0_0
      base64_encode_block@%codechar.0_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.14.0_0
      base64_encode_block@%plainchar.0_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@LeafBlock
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%_1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%_0_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%SwitchLeaf_0 (= base64_encode_block@%_1_0 0))
         (not base64_encode_block@%SwitchLeaf_0)
         (= base64_encode_block@%shadow.mem.14.4_0 base64_encode_block@%sm15_0)
         (= base64_encode_block@%shadow.mem.0.4_0 base64_encode_block@%sm16_0)
         (= base64_encode_block@%retval.0.in_0 0))
    (base64_encode_block@return
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%shadow.mem.14.4_0
      base64_encode_block@%sm16_0
      base64_encode_block@%shadow.mem.0.4_0
      base64_encode_block@%retval.0.in_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@sw.bb
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%shadow.mem.0.0_0
           base64_encode_block@%result.0_0
           base64_encode_block@%codechar.0_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.14.0_0
           base64_encode_block@%plainchar.0_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%cmp_0
            (= base64_encode_block@%plainchar.0_0
               base64_encode_block@%add.ptr_0))
         base64_encode_block@%cmp_0)
    (base64_encode_block@if.then
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%shadow.mem.0.0_0
      base64_encode_block@%result.0_0
      base64_encode_block@%codechar.0_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.14.0_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@sw.bb
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%shadow.mem.0.0_0
           base64_encode_block@%result.0_0
           base64_encode_block@%codechar.0_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.14.0_0
           base64_encode_block@%plainchar.0_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%cmp_0
            (= base64_encode_block@%plainchar.0_0
               base64_encode_block@%add.ptr_0))
         (not base64_encode_block@%cmp_0))
    (base64_encode_block@if.end
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%shadow.mem.0.0_0
      base64_encode_block@%codechar.0_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.14.0_0
      base64_encode_block@%plainchar.0_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (let ((a!1 (= base64_encode_block@%result2_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 4)))
      (a!2 (= base64_encode_block@%step3_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 0))))
  (=> (and (base64_encode_block@if.then
             @.str_0
             base64_encode_block@%sm13_0
             base64_encode_block@%sm14_0
             base64_encode_block@%sm15_0
             base64_encode_block@%sm16_0
             base64_encode_block@%state_in_0
             base64_encode_block@%shadow.mem.0.0_0
             base64_encode_block@%result.0_0
             base64_encode_block@%codechar.0_0
             base64_encode_block@%code_out_0
             base64_encode_block@%shadow.mem.14.0_0
             base64_encode_block@%plaintext_in_0
             base64_encode_block@%length_in_0)
           true
           a!1
           (or (<= base64_encode_block@%state_in_0 0)
               (> base64_encode_block@%result2_0 0))
           (> base64_encode_block@%state_in_0 0)
           (= base64_encode_block@%sm_0
              (store base64_encode_block@%shadow.mem.0.0_0
                     base64_encode_block@%result2_0
                     base64_encode_block@%result.0_0))
           a!2
           (or (<= base64_encode_block@%state_in_0 0)
               (> base64_encode_block@%step3_0 0))
           (= base64_encode_block@%sm1_0
              (store base64_encode_block@%sm_0 base64_encode_block@%step3_0 0))
           (= base64_encode_block@%sub.ptr.lhs.cast_0
              base64_encode_block@%codechar.0_0)
           (= base64_encode_block@%sub.ptr.rhs.cast_0
              base64_encode_block@%code_out_0)
           (= base64_encode_block@%sub.ptr.sub_0
              (- base64_encode_block@%sub.ptr.lhs.cast_0
                 base64_encode_block@%sub.ptr.rhs.cast_0))
           (= base64_encode_block@%shadow.mem.14.4_0
              base64_encode_block@%shadow.mem.14.0_0)
           (= base64_encode_block@%shadow.mem.0.4_0 base64_encode_block@%sm1_0)
           (= base64_encode_block@%retval.0.in_0
              base64_encode_block@%sub.ptr.sub_0))
      (base64_encode_block@return
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%shadow.mem.14.4_0
        base64_encode_block@%sm16_0
        base64_encode_block@%shadow.mem.0.4_0
        base64_encode_block@%retval.0.in_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (let ((a!1 (and (base64_encode_block@if.end
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%shadow.mem.0.0_0
                  base64_encode_block@%codechar.0_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%shadow.mem.14.0_0
                  base64_encode_block@%plainchar.0_0
                  base64_encode_block@%add.ptr_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%incdec.ptr_0
                   (+ base64_encode_block@%plainchar.0_0 (* 1 1)))
                (= base64_encode_block@%_2_0
                   (select base64_encode_block@%sm14_0
                           base64_encode_block@%plainchar.0_0))
                (=> (>= base64_encode_block@%_2_0 0)
                    (= base64_encode_block@%_3_0
                       (div base64_encode_block@%_2_0 4)))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_block@%sm13_0
                  base64_encode_block@%_3_0
                  @.str_0
                  base64_encode_block@%call_0)
                (= base64_encode_block@%incdec.ptr6_0
                   (+ base64_encode_block@%codechar.0_0 (* 1 1)))
                (= base64_encode_block@%sm2_0
                   (store base64_encode_block@%shadow.mem.14.0_0
                          base64_encode_block@%codechar.0_0
                          base64_encode_block@%call_0))
                (= base64_encode_block@%_4_0 (* base64_encode_block@%_2_0 16))
                (= base64_encode_block@%shadow.mem.14.1_0
                   base64_encode_block@%sm2_0)
                (= base64_encode_block@%shadow.mem.0.1_0
                   base64_encode_block@%shadow.mem.0.0_0)
                (= base64_encode_block@%plainchar.1_0
                   base64_encode_block@%incdec.ptr_0)
                (= base64_encode_block@%codechar.1_0
                   base64_encode_block@%incdec.ptr6_0)
                (= base64_encode_block@%result.1_0 base64_encode_block@%_5_0))))
  (=> a!1
      (base64_encode_block@sw.bb10
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%shadow.mem.0.1_0
        base64_encode_block@%result.1_0
        base64_encode_block@%codechar.1_0
        base64_encode_block@%shadow.mem.14.1_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%plainchar.1_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (=> (and (base64_encode_block@sw.bb10
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.0.1_0
           base64_encode_block@%result.1_0
           base64_encode_block@%codechar.1_0
           base64_encode_block@%shadow.mem.14.1_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plainchar.1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%cmp11_0
            (= base64_encode_block@%plainchar.1_0
               base64_encode_block@%add.ptr_0))
         base64_encode_block@%cmp11_0)
    (base64_encode_block@if.then13
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.0.1_0
      base64_encode_block@%result.1_0
      base64_encode_block@%codechar.1_0
      base64_encode_block@%shadow.mem.14.1_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@sw.bb10
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.0.1_0
           base64_encode_block@%result.1_0
           base64_encode_block@%codechar.1_0
           base64_encode_block@%shadow.mem.14.1_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plainchar.1_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%cmp11_0
            (= base64_encode_block@%plainchar.1_0
               base64_encode_block@%add.ptr_0))
         (not base64_encode_block@%cmp11_0))
    (base64_encode_block@if.end20
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.0.1_0
      base64_encode_block@%result.1_0
      base64_encode_block@%codechar.1_0
      base64_encode_block@%shadow.mem.14.1_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plainchar.1_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (let ((a!1 (= base64_encode_block@%result14_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 4)))
      (a!2 (= base64_encode_block@%step15_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 0))))
  (=> (and (base64_encode_block@if.then13
             @.str_0
             base64_encode_block@%sm13_0
             base64_encode_block@%sm14_0
             base64_encode_block@%sm15_0
             base64_encode_block@%sm16_0
             base64_encode_block@%state_in_0
             base64_encode_block@%code_out_0
             base64_encode_block@%shadow.mem.0.1_0
             base64_encode_block@%result.1_0
             base64_encode_block@%codechar.1_0
             base64_encode_block@%shadow.mem.14.1_0
             base64_encode_block@%plaintext_in_0
             base64_encode_block@%length_in_0)
           true
           a!1
           (or (<= base64_encode_block@%state_in_0 0)
               (> base64_encode_block@%result14_0 0))
           (> base64_encode_block@%state_in_0 0)
           (= base64_encode_block@%sm3_0
              (store base64_encode_block@%shadow.mem.0.1_0
                     base64_encode_block@%result14_0
                     base64_encode_block@%result.1_0))
           a!2
           (or (<= base64_encode_block@%state_in_0 0)
               (> base64_encode_block@%step15_0 0))
           (= base64_encode_block@%sm4_0
              (store base64_encode_block@%sm3_0 base64_encode_block@%step15_0 1))
           (= base64_encode_block@%sub.ptr.lhs.cast16_0
              base64_encode_block@%codechar.1_0)
           (= base64_encode_block@%sub.ptr.rhs.cast17_0
              base64_encode_block@%code_out_0)
           (= base64_encode_block@%sub.ptr.sub18_0
              (- base64_encode_block@%sub.ptr.lhs.cast16_0
                 base64_encode_block@%sub.ptr.rhs.cast17_0))
           (= base64_encode_block@%shadow.mem.14.4_0
              base64_encode_block@%shadow.mem.14.1_0)
           (= base64_encode_block@%shadow.mem.0.4_0 base64_encode_block@%sm4_0)
           (= base64_encode_block@%retval.0.in_0
              base64_encode_block@%sub.ptr.sub18_0))
      (base64_encode_block@return
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%shadow.mem.14.4_0
        base64_encode_block@%sm16_0
        base64_encode_block@%shadow.mem.0.4_0
        base64_encode_block@%retval.0.in_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (let ((a!1 (and (base64_encode_block@if.end20
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%shadow.mem.0.1_0
                  base64_encode_block@%result.1_0
                  base64_encode_block@%codechar.1_0
                  base64_encode_block@%shadow.mem.14.1_0
                  base64_encode_block@%add.ptr_0
                  base64_encode_block@%plainchar.1_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%incdec.ptr21_0
                   (+ base64_encode_block@%plainchar.1_0 (* 1 1)))
                (= base64_encode_block@%_6_0
                   (select base64_encode_block@%sm14_0
                           base64_encode_block@%plainchar.1_0))
                (=> (>= base64_encode_block@%_6_0 0)
                    (= base64_encode_block@%_7_0
                       (div base64_encode_block@%_6_0 16)))
                (=> (= base64_encode_block@%result.1_0 0)
                    (= base64_encode_block@%or_0 base64_encode_block@%_7_0))
                (=> (= base64_encode_block@%_7_0 0)
                    (= base64_encode_block@%or_0
                       base64_encode_block@%result.1_0))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_block@%sm13_0
                  base64_encode_block@%or_0
                  @.str_0
                  base64_encode_block@%call27_0)
                (= base64_encode_block@%incdec.ptr28_0
                   (+ base64_encode_block@%codechar.1_0 (* 1 1)))
                (= base64_encode_block@%sm5_0
                   (store base64_encode_block@%shadow.mem.14.1_0
                          base64_encode_block@%codechar.1_0
                          base64_encode_block@%call27_0))
                (= base64_encode_block@%_8_0 (* base64_encode_block@%_6_0 4))
                (= base64_encode_block@%shadow.mem.14.2_0
                   base64_encode_block@%sm5_0)
                (= base64_encode_block@%shadow.mem.0.2_0
                   base64_encode_block@%shadow.mem.0.1_0)
                (= base64_encode_block@%plainchar.2_0
                   base64_encode_block@%incdec.ptr21_0)
                (= base64_encode_block@%codechar.2_0
                   base64_encode_block@%incdec.ptr28_0)
                (= base64_encode_block@%result.2_0 base64_encode_block@%_9_0))))
  (=> a!1
      (base64_encode_block@sw.bb33
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%shadow.mem.0.2_0
        base64_encode_block@%result.2_0
        base64_encode_block@%codechar.2_0
        base64_encode_block@%shadow.mem.14.2_0
        base64_encode_block@%plainchar.2_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (=> (and (base64_encode_block@sw.bb33
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.0.2_0
           base64_encode_block@%result.2_0
           base64_encode_block@%codechar.2_0
           base64_encode_block@%shadow.mem.14.2_0
           base64_encode_block@%plainchar.2_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%cmp34_0
            (= base64_encode_block@%plainchar.2_0
               base64_encode_block@%add.ptr_0))
         base64_encode_block@%cmp34_0)
    (base64_encode_block@if.then36
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.0.2_0
      base64_encode_block@%result.2_0
      base64_encode_block@%codechar.2_0
      base64_encode_block@%shadow.mem.14.2_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@sw.bb33
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.0.2_0
           base64_encode_block@%result.2_0
           base64_encode_block@%codechar.2_0
           base64_encode_block@%shadow.mem.14.2_0
           base64_encode_block@%plainchar.2_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%cmp34_0
            (= base64_encode_block@%plainchar.2_0
               base64_encode_block@%add.ptr_0))
         (not base64_encode_block@%cmp34_0))
    (base64_encode_block@if.end43
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.0.2_0
      base64_encode_block@%result.2_0
      base64_encode_block@%codechar.2_0
      base64_encode_block@%shadow.mem.14.2_0
      base64_encode_block@%plainchar.2_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (let ((a!1 (= base64_encode_block@%result37_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 4)))
      (a!2 (= base64_encode_block@%step38_0
              (+ (+ base64_encode_block@%state_in_0 (* 0 12)) 0))))
  (=> (and (base64_encode_block@if.then36
             @.str_0
             base64_encode_block@%sm13_0
             base64_encode_block@%sm14_0
             base64_encode_block@%sm15_0
             base64_encode_block@%sm16_0
             base64_encode_block@%state_in_0
             base64_encode_block@%code_out_0
             base64_encode_block@%shadow.mem.0.2_0
             base64_encode_block@%result.2_0
             base64_encode_block@%codechar.2_0
             base64_encode_block@%shadow.mem.14.2_0
             base64_encode_block@%plaintext_in_0
             base64_encode_block@%length_in_0)
           true
           a!1
           (or (<= base64_encode_block@%state_in_0 0)
               (> base64_encode_block@%result37_0 0))
           (> base64_encode_block@%state_in_0 0)
           (= base64_encode_block@%sm6_0
              (store base64_encode_block@%shadow.mem.0.2_0
                     base64_encode_block@%result37_0
                     base64_encode_block@%result.2_0))
           a!2
           (or (<= base64_encode_block@%state_in_0 0)
               (> base64_encode_block@%step38_0 0))
           (= base64_encode_block@%sm7_0
              (store base64_encode_block@%sm6_0 base64_encode_block@%step38_0 2))
           (= base64_encode_block@%sub.ptr.lhs.cast39_0
              base64_encode_block@%codechar.2_0)
           (= base64_encode_block@%sub.ptr.rhs.cast40_0
              base64_encode_block@%code_out_0)
           (= base64_encode_block@%sub.ptr.sub41_0
              (- base64_encode_block@%sub.ptr.lhs.cast39_0
                 base64_encode_block@%sub.ptr.rhs.cast40_0))
           (= base64_encode_block@%shadow.mem.14.4_0
              base64_encode_block@%shadow.mem.14.2_0)
           (= base64_encode_block@%shadow.mem.0.4_0 base64_encode_block@%sm7_0)
           (= base64_encode_block@%retval.0.in_0
              base64_encode_block@%sub.ptr.sub41_0))
      (base64_encode_block@return
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%shadow.mem.14.4_0
        base64_encode_block@%sm16_0
        base64_encode_block@%shadow.mem.0.4_0
        base64_encode_block@%retval.0.in_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (let ((a!1 (and (base64_encode_block@if.end43
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%shadow.mem.0.2_0
                  base64_encode_block@%result.2_0
                  base64_encode_block@%codechar.2_0
                  base64_encode_block@%shadow.mem.14.2_0
                  base64_encode_block@%plainchar.2_0
                  base64_encode_block@%add.ptr_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%incdec.ptr44_0
                   (+ base64_encode_block@%plainchar.2_0 (* 1 1)))
                (= base64_encode_block@%_10_0
                   (select base64_encode_block@%sm14_0
                           base64_encode_block@%plainchar.2_0))
                (=> (>= base64_encode_block@%_10_0 0)
                    (= base64_encode_block@%_11_0
                       (div base64_encode_block@%_10_0 64)))
                (=> (= base64_encode_block@%result.2_0 0)
                    (= base64_encode_block@%or49_0 base64_encode_block@%_11_0))
                (=> (= base64_encode_block@%_11_0 0)
                    (= base64_encode_block@%or49_0
                       base64_encode_block@%result.2_0))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_block@%sm13_0
                  base64_encode_block@%or49_0
                  @.str_0
                  base64_encode_block@%call51_0)
                (= base64_encode_block@%incdec.ptr52_0
                   (+ base64_encode_block@%codechar.2_0 (* 1 1)))
                (= base64_encode_block@%sm8_0
                   (store base64_encode_block@%shadow.mem.14.2_0
                          base64_encode_block@%codechar.2_0
                          base64_encode_block@%call51_0))
                (= base64_encode_block@%_12_0
                   (mod base64_encode_block@%_10_0 64))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_block@%sm13_0
                  base64_encode_block@%_12_0
                  @.str_0
                  base64_encode_block@%call57_0)
                (= base64_encode_block@%incdec.ptr58_0
                   (+ base64_encode_block@%codechar.2_0 (* 2 1)))
                (> base64_encode_block@%codechar.2_0 0)
                (= base64_encode_block@%sm9_0
                   (store base64_encode_block@%sm8_0
                          base64_encode_block@%incdec.ptr52_0
                          base64_encode_block@%call57_0))
                (= base64_encode_block@%stepcount_0
                   (+ base64_encode_block@%state_in_0 (* 0 12) 8))
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%stepcount_0 0))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%_13_0
                   (select base64_encode_block@%shadow.mem.0.2_0
                           base64_encode_block@%stepcount_0))
                (= base64_encode_block@%inc_0 (+ base64_encode_block@%_13_0 1))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%sm10_0
                   (store base64_encode_block@%shadow.mem.0.2_0
                          base64_encode_block@%stepcount_0
                          base64_encode_block@%inc_0))
                (= base64_encode_block@%cmp60_0
                   (= base64_encode_block@%inc_0 18))
                base64_encode_block@%cmp60_0)))
  (=> a!1
      (base64_encode_block@if.then62
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%codechar.2_0
        base64_encode_block@%incdec.ptr44_0
        base64_encode_block@%_12_0
        base64_encode_block@%sm9_0
        base64_encode_block@%incdec.ptr58_0
        base64_encode_block@%sm10_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (let ((a!1 (and (base64_encode_block@if.end43
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%shadow.mem.0.2_0
                  base64_encode_block@%result.2_0
                  base64_encode_block@%codechar.2_0
                  base64_encode_block@%shadow.mem.14.2_0
                  base64_encode_block@%plainchar.2_0
                  base64_encode_block@%add.ptr_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%incdec.ptr44_0
                   (+ base64_encode_block@%plainchar.2_0 (* 1 1)))
                (= base64_encode_block@%_10_0
                   (select base64_encode_block@%sm14_0
                           base64_encode_block@%plainchar.2_0))
                (=> (>= base64_encode_block@%_10_0 0)
                    (= base64_encode_block@%_11_0
                       (div base64_encode_block@%_10_0 64)))
                (=> (= base64_encode_block@%result.2_0 0)
                    (= base64_encode_block@%or49_0 base64_encode_block@%_11_0))
                (=> (= base64_encode_block@%_11_0 0)
                    (= base64_encode_block@%or49_0
                       base64_encode_block@%result.2_0))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_block@%sm13_0
                  base64_encode_block@%or49_0
                  @.str_0
                  base64_encode_block@%call51_0)
                (= base64_encode_block@%incdec.ptr52_0
                   (+ base64_encode_block@%codechar.2_0 (* 1 1)))
                (= base64_encode_block@%sm8_0
                   (store base64_encode_block@%shadow.mem.14.2_0
                          base64_encode_block@%codechar.2_0
                          base64_encode_block@%call51_0))
                (= base64_encode_block@%_12_0
                   (mod base64_encode_block@%_10_0 64))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_block@%sm13_0
                  base64_encode_block@%_12_0
                  @.str_0
                  base64_encode_block@%call57_0)
                (= base64_encode_block@%incdec.ptr58_0
                   (+ base64_encode_block@%codechar.2_0 (* 2 1)))
                (> base64_encode_block@%codechar.2_0 0)
                (= base64_encode_block@%sm9_0
                   (store base64_encode_block@%sm8_0
                          base64_encode_block@%incdec.ptr52_0
                          base64_encode_block@%call57_0))
                (= base64_encode_block@%stepcount_0
                   (+ base64_encode_block@%state_in_0 (* 0 12) 8))
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%stepcount_0 0))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%_13_0
                   (select base64_encode_block@%shadow.mem.0.2_0
                           base64_encode_block@%stepcount_0))
                (= base64_encode_block@%inc_0 (+ base64_encode_block@%_13_0 1))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%sm10_0
                   (store base64_encode_block@%shadow.mem.0.2_0
                          base64_encode_block@%stepcount_0
                          base64_encode_block@%inc_0))
                (= base64_encode_block@%cmp60_0
                   (= base64_encode_block@%inc_0 18))
                (not base64_encode_block@%cmp60_0)
                (= base64_encode_block@%shadow.mem.14.3_0
                   base64_encode_block@%sm9_0)
                (= base64_encode_block@%shadow.mem.0.3_0
                   base64_encode_block@%sm10_0)
                (= base64_encode_block@%codechar.3_0
                   base64_encode_block@%incdec.ptr58_0))))
  (=> a!1
      (base64_encode_block@if.end65
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%shadow.mem.14.3_0
        base64_encode_block@%shadow.mem.0.3_0
        base64_encode_block@%incdec.ptr44_0
        base64_encode_block@%codechar.3_0
        base64_encode_block@%_12_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (let ((a!1 (and (base64_encode_block@if.then62
                  @.str_0
                  base64_encode_block@%sm13_0
                  base64_encode_block@%sm14_0
                  base64_encode_block@%sm15_0
                  base64_encode_block@%sm16_0
                  base64_encode_block@%state_in_0
                  base64_encode_block@%code_out_0
                  base64_encode_block@%codechar.2_0
                  base64_encode_block@%incdec.ptr44_0
                  base64_encode_block@%_12_0
                  base64_encode_block@%sm9_0
                  base64_encode_block@%incdec.ptr58_0
                  base64_encode_block@%sm10_0
                  base64_encode_block@%add.ptr_0
                  base64_encode_block@%plaintext_in_0
                  base64_encode_block@%length_in_0)
                true
                (= base64_encode_block@%incdec.ptr63_0
                   (+ base64_encode_block@%codechar.2_0 (* 3 1)))
                (> base64_encode_block@%codechar.2_0 0)
                (= base64_encode_block@%sm11_0
                   (store base64_encode_block@%sm9_0
                          base64_encode_block@%incdec.ptr58_0
                          10))
                (= base64_encode_block@%stepcount64_0
                   (+ base64_encode_block@%state_in_0 (* 0 12) 8))
                (or (<= base64_encode_block@%state_in_0 0)
                    (> base64_encode_block@%stepcount64_0 0))
                (> base64_encode_block@%state_in_0 0)
                (= base64_encode_block@%sm12_0
                   (store base64_encode_block@%sm10_0
                          base64_encode_block@%stepcount64_0
                          0))
                (= base64_encode_block@%shadow.mem.14.3_0
                   base64_encode_block@%sm11_0)
                (= base64_encode_block@%shadow.mem.0.3_0
                   base64_encode_block@%sm12_0)
                (= base64_encode_block@%codechar.3_0
                   base64_encode_block@%incdec.ptr63_0))))
  (=> a!1
      (base64_encode_block@if.end65
        @.str_0
        base64_encode_block@%sm13_0
        base64_encode_block@%sm14_0
        base64_encode_block@%sm15_0
        base64_encode_block@%sm16_0
        base64_encode_block@%state_in_0
        base64_encode_block@%code_out_0
        base64_encode_block@%shadow.mem.14.3_0
        base64_encode_block@%shadow.mem.0.3_0
        base64_encode_block@%incdec.ptr44_0
        base64_encode_block@%codechar.3_0
        base64_encode_block@%_12_0
        base64_encode_block@%add.ptr_0
        base64_encode_block@%plaintext_in_0
        base64_encode_block@%length_in_0))))
(rule (=> (and (base64_encode_block@if.end65
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%shadow.mem.14.3_0
           base64_encode_block@%shadow.mem.0.3_0
           base64_encode_block@%incdec.ptr44_0
           base64_encode_block@%codechar.3_0
           base64_encode_block@%_12_0
           base64_encode_block@%add.ptr_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%shadow.mem.14.0_0
            base64_encode_block@%shadow.mem.14.3_0)
         (= base64_encode_block@%shadow.mem.0.0_0
            base64_encode_block@%shadow.mem.0.3_0)
         (= base64_encode_block@%plainchar.0_0
            base64_encode_block@%incdec.ptr44_0)
         (= base64_encode_block@%codechar.0_0 base64_encode_block@%codechar.3_0)
         (= base64_encode_block@%result.0_0 base64_encode_block@%_12_0))
    (base64_encode_block@sw.bb
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%sm16_0
      base64_encode_block@%state_in_0
      base64_encode_block@%shadow.mem.0.0_0
      base64_encode_block@%result.0_0
      base64_encode_block@%codechar.0_0
      base64_encode_block@%code_out_0
      base64_encode_block@%shadow.mem.14.0_0
      base64_encode_block@%plainchar.0_0
      base64_encode_block@%add.ptr_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@NewDefault
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%sm16_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%shadow.mem.14.4_0 base64_encode_block@%sm15_0)
         (= base64_encode_block@%shadow.mem.0.4_0 base64_encode_block@%sm16_0)
         (= base64_encode_block@%retval.0.in_0 0))
    (base64_encode_block@return
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%shadow.mem.14.4_0
      base64_encode_block@%sm16_0
      base64_encode_block@%shadow.mem.0.4_0
      base64_encode_block@%retval.0.in_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (and (base64_encode_block@return
           @.str_0
           base64_encode_block@%sm13_0
           base64_encode_block@%sm14_0
           base64_encode_block@%sm15_0
           base64_encode_block@%shadow.mem.14.4_0
           base64_encode_block@%sm16_0
           base64_encode_block@%shadow.mem.0.4_0
           base64_encode_block@%retval.0.in_0
           base64_encode_block@%state_in_0
           base64_encode_block@%code_out_0
           base64_encode_block@%plaintext_in_0
           base64_encode_block@%length_in_0)
         true
         (= base64_encode_block@%retval.0_0 base64_encode_block@%retval.0.in_0))
    (base64_encode_block@return.split
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%shadow.mem.14.4_0
      base64_encode_block@%sm16_0
      base64_encode_block@%shadow.mem.0.4_0
      base64_encode_block@%retval.0_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)))
(rule (=> (base64_encode_block@return.split
      @.str_0
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%shadow.mem.14.4_0
      base64_encode_block@%sm16_0
      base64_encode_block@%shadow.mem.0.4_0
      base64_encode_block@%retval.0_0
      base64_encode_block@%state_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0)
    (base64_encode_block
      true
      false
      false
      base64_encode_block@%sm13_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm14_0
      base64_encode_block@%sm15_0
      base64_encode_block@%shadow.mem.14.4_0
      base64_encode_block@%sm16_0
      base64_encode_block@%shadow.mem.0.4_0
      base64_encode_block@%plaintext_in_0
      base64_encode_block@%length_in_0
      base64_encode_block@%code_out_0
      base64_encode_block@%state_in_0
      @.str_0
      base64_encode_block@%retval.0_0)))
(rule (base64_encode_blockend
  true
  true
  true
  base64_encode_blockend@%sm6_0
  base64_encode_blockend@%sm7_0
  base64_encode_blockend@%sm5_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%code_out_0
  base64_encode_blockend@%state_in_0
  @.str_0
  base64_encode_blockend@%conv_0))
(rule (base64_encode_blockend
  false
  true
  true
  base64_encode_blockend@%sm6_0
  base64_encode_blockend@%sm7_0
  base64_encode_blockend@%sm5_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%code_out_0
  base64_encode_blockend@%state_in_0
  @.str_0
  base64_encode_blockend@%conv_0))
(rule (base64_encode_blockend
  false
  false
  false
  base64_encode_blockend@%sm6_0
  base64_encode_blockend@%sm7_0
  base64_encode_blockend@%sm5_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%code_out_0
  base64_encode_blockend@%state_in_0
  @.str_0
  base64_encode_blockend@%conv_0))
(rule (base64_encode_blockend@entry
  @.str_0
  base64_encode_blockend@%sm6_0
  base64_encode_blockend@%sm7_0
  base64_encode_blockend@%sm8_0
  base64_encode_blockend@%code_out_0
  base64_encode_blockend@%state_in_0))
(rule (let ((a!1 (and (base64_encode_blockend@entry
                  @.str_0
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%sm7_0
                  base64_encode_blockend@%sm8_0
                  base64_encode_blockend@%code_out_0
                  base64_encode_blockend@%state_in_0)
                true
                (= base64_encode_blockend@%step_0
                   (+ base64_encode_blockend@%state_in_0 (* 0 12) 0))
                (or (<= base64_encode_blockend@%state_in_0 0)
                    (> base64_encode_blockend@%step_0 0))
                (= base64_encode_blockend@%_0_0
                   (select base64_encode_blockend@%sm8_0
                           base64_encode_blockend@%step_0))
                (= base64_encode_blockend@%Pivot_0
                   (< base64_encode_blockend@%_0_0 2))
                base64_encode_blockend@%Pivot_0)))
  (=> a!1
      (base64_encode_blockend@LeafBlock
        @.str_0
        base64_encode_blockend@%sm6_0
        base64_encode_blockend@%sm7_0
        base64_encode_blockend@%sm8_0
        base64_encode_blockend@%code_out_0
        base64_encode_blockend@%state_in_0
        base64_encode_blockend@%_0_0))))
(rule (let ((a!1 (and (base64_encode_blockend@entry
                  @.str_0
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%sm7_0
                  base64_encode_blockend@%sm8_0
                  base64_encode_blockend@%code_out_0
                  base64_encode_blockend@%state_in_0)
                true
                (= base64_encode_blockend@%step_0
                   (+ base64_encode_blockend@%state_in_0 (* 0 12) 0))
                (or (<= base64_encode_blockend@%state_in_0 0)
                    (> base64_encode_blockend@%step_0 0))
                (= base64_encode_blockend@%_0_0
                   (select base64_encode_blockend@%sm8_0
                           base64_encode_blockend@%step_0))
                (= base64_encode_blockend@%Pivot_0
                   (< base64_encode_blockend@%_0_0 2))
                (not base64_encode_blockend@%Pivot_0))))
  (=> a!1
      (base64_encode_blockend@LeafBlock1
        @.str_0
        base64_encode_blockend@%sm6_0
        base64_encode_blockend@%sm7_0
        base64_encode_blockend@%sm8_0
        base64_encode_blockend@%code_out_0
        base64_encode_blockend@%state_in_0
        base64_encode_blockend@%_0_0))))
(rule (=> (and (base64_encode_blockend@LeafBlock1
           @.str_0
           base64_encode_blockend@%sm6_0
           base64_encode_blockend@%sm7_0
           base64_encode_blockend@%sm8_0
           base64_encode_blockend@%code_out_0
           base64_encode_blockend@%state_in_0
           base64_encode_blockend@%_0_0)
         true
         (= base64_encode_blockend@%SwitchLeaf2_0
            (= base64_encode_blockend@%_0_0 2))
         base64_encode_blockend@%SwitchLeaf2_0)
    (base64_encode_blockend@sw.bb3
      @.str_0
      base64_encode_blockend@%sm6_0
      base64_encode_blockend@%sm7_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%code_out_0
      base64_encode_blockend@%state_in_0)))
(rule (=> (and (base64_encode_blockend@LeafBlock1
           @.str_0
           base64_encode_blockend@%sm6_0
           base64_encode_blockend@%sm7_0
           base64_encode_blockend@%sm8_0
           base64_encode_blockend@%code_out_0
           base64_encode_blockend@%state_in_0
           base64_encode_blockend@%_0_0)
         true
         (= base64_encode_blockend@%SwitchLeaf2_0
            (= base64_encode_blockend@%_0_0 2))
         (not base64_encode_blockend@%SwitchLeaf2_0)
         (= base64_encode_blockend@%shadow.mem.14.0_0
            base64_encode_blockend@%sm7_0)
         (= base64_encode_blockend@%codechar.0_0
            base64_encode_blockend@%code_out_0))
    (base64_encode_blockend@sw.epilog
      @.str_0
      base64_encode_blockend@%sm6_0
      base64_encode_blockend@%sm7_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%codechar.0_0
      base64_encode_blockend@%shadow.mem.14.0_0
      base64_encode_blockend@%code_out_0
      base64_encode_blockend@%state_in_0)))
(rule (=> (and (base64_encode_blockend@LeafBlock
           @.str_0
           base64_encode_blockend@%sm6_0
           base64_encode_blockend@%sm7_0
           base64_encode_blockend@%sm8_0
           base64_encode_blockend@%code_out_0
           base64_encode_blockend@%state_in_0
           base64_encode_blockend@%_0_0)
         true
         (= base64_encode_blockend@%SwitchLeaf_0
            (= base64_encode_blockend@%_0_0 1))
         base64_encode_blockend@%SwitchLeaf_0)
    (base64_encode_blockend@sw.bb
      @.str_0
      base64_encode_blockend@%sm6_0
      base64_encode_blockend@%sm7_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%code_out_0
      base64_encode_blockend@%state_in_0)))
(rule (=> (and (base64_encode_blockend@LeafBlock
           @.str_0
           base64_encode_blockend@%sm6_0
           base64_encode_blockend@%sm7_0
           base64_encode_blockend@%sm8_0
           base64_encode_blockend@%code_out_0
           base64_encode_blockend@%state_in_0
           base64_encode_blockend@%_0_0)
         true
         (= base64_encode_blockend@%SwitchLeaf_0
            (= base64_encode_blockend@%_0_0 1))
         (not base64_encode_blockend@%SwitchLeaf_0)
         (= base64_encode_blockend@%shadow.mem.14.0_0
            base64_encode_blockend@%sm7_0)
         (= base64_encode_blockend@%codechar.0_0
            base64_encode_blockend@%code_out_0))
    (base64_encode_blockend@sw.epilog
      @.str_0
      base64_encode_blockend@%sm6_0
      base64_encode_blockend@%sm7_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%codechar.0_0
      base64_encode_blockend@%shadow.mem.14.0_0
      base64_encode_blockend@%code_out_0
      base64_encode_blockend@%state_in_0)))
(rule (let ((a!1 (and (base64_encode_blockend@sw.bb
                  @.str_0
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%sm7_0
                  base64_encode_blockend@%sm8_0
                  base64_encode_blockend@%code_out_0
                  base64_encode_blockend@%state_in_0)
                true
                (= base64_encode_blockend@%result_0
                   (+ base64_encode_blockend@%state_in_0 (* 0 12) 4))
                (or (<= base64_encode_blockend@%state_in_0 0)
                    (> base64_encode_blockend@%result_0 0))
                (> base64_encode_blockend@%state_in_0 0)
                (= base64_encode_blockend@%_1_0
                   (select base64_encode_blockend@%sm8_0
                           base64_encode_blockend@%result_0))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%_1_0
                  @.str_0
                  base64_encode_blockend@%call_0)
                (= base64_encode_blockend@%incdec.ptr_0
                   (+ base64_encode_blockend@%code_out_0 (* 1 1)))
                (= base64_encode_blockend@%sm_0
                   (store base64_encode_blockend@%sm7_0
                          base64_encode_blockend@%code_out_0
                          base64_encode_blockend@%call_0))
                (= base64_encode_blockend@%incdec.ptr1_0
                   (+ base64_encode_blockend@%code_out_0 (* 2 1)))
                (> base64_encode_blockend@%code_out_0 0)
                (= base64_encode_blockend@%sm1_0
                   (store base64_encode_blockend@%sm_0
                          base64_encode_blockend@%incdec.ptr_0
                          61))
                (= base64_encode_blockend@%incdec.ptr2_0
                   (+ base64_encode_blockend@%code_out_0 (* 3 1)))
                (> base64_encode_blockend@%code_out_0 0)
                (= base64_encode_blockend@%sm2_0
                   (store base64_encode_blockend@%sm1_0
                          base64_encode_blockend@%incdec.ptr1_0
                          61))
                (= base64_encode_blockend@%shadow.mem.14.0_0
                   base64_encode_blockend@%sm2_0)
                (= base64_encode_blockend@%codechar.0_0
                   base64_encode_blockend@%incdec.ptr2_0))))
  (=> a!1
      (base64_encode_blockend@sw.epilog
        @.str_0
        base64_encode_blockend@%sm6_0
        base64_encode_blockend@%sm7_0
        base64_encode_blockend@%sm8_0
        base64_encode_blockend@%codechar.0_0
        base64_encode_blockend@%shadow.mem.14.0_0
        base64_encode_blockend@%code_out_0
        base64_encode_blockend@%state_in_0))))
(rule (let ((a!1 (and (base64_encode_blockend@sw.bb3
                  @.str_0
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%sm7_0
                  base64_encode_blockend@%sm8_0
                  base64_encode_blockend@%code_out_0
                  base64_encode_blockend@%state_in_0)
                true
                (= base64_encode_blockend@%result4_0
                   (+ base64_encode_blockend@%state_in_0 (* 0 12) 4))
                (or (<= base64_encode_blockend@%state_in_0 0)
                    (> base64_encode_blockend@%result4_0 0))
                (> base64_encode_blockend@%state_in_0 0)
                (= base64_encode_blockend@%_2_0
                   (select base64_encode_blockend@%sm8_0
                           base64_encode_blockend@%result4_0))
                (base64_encode_value
                  true
                  false
                  false
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%_2_0
                  @.str_0
                  base64_encode_blockend@%call5_0)
                (= base64_encode_blockend@%incdec.ptr6_0
                   (+ base64_encode_blockend@%code_out_0 (* 1 1)))
                (= base64_encode_blockend@%sm3_0
                   (store base64_encode_blockend@%sm7_0
                          base64_encode_blockend@%code_out_0
                          base64_encode_blockend@%call5_0))
                (= base64_encode_blockend@%incdec.ptr7_0
                   (+ base64_encode_blockend@%code_out_0 (* 2 1)))
                (> base64_encode_blockend@%code_out_0 0)
                (= base64_encode_blockend@%sm4_0
                   (store base64_encode_blockend@%sm3_0
                          base64_encode_blockend@%incdec.ptr6_0
                          61))
                (= base64_encode_blockend@%shadow.mem.14.0_0
                   base64_encode_blockend@%sm4_0)
                (= base64_encode_blockend@%codechar.0_0
                   base64_encode_blockend@%incdec.ptr7_0))))
  (=> a!1
      (base64_encode_blockend@sw.epilog
        @.str_0
        base64_encode_blockend@%sm6_0
        base64_encode_blockend@%sm7_0
        base64_encode_blockend@%sm8_0
        base64_encode_blockend@%codechar.0_0
        base64_encode_blockend@%shadow.mem.14.0_0
        base64_encode_blockend@%code_out_0
        base64_encode_blockend@%state_in_0))))
(rule (let ((a!1 (and (base64_encode_blockend@sw.epilog
                  @.str_0
                  base64_encode_blockend@%sm6_0
                  base64_encode_blockend@%sm7_0
                  base64_encode_blockend@%sm8_0
                  base64_encode_blockend@%codechar.0_0
                  base64_encode_blockend@%shadow.mem.14.0_0
                  base64_encode_blockend@%code_out_0
                  base64_encode_blockend@%state_in_0)
                true
                (= base64_encode_blockend@%incdec.ptr9_0
                   (+ base64_encode_blockend@%codechar.0_0 (* 1 1)))
                (= base64_encode_blockend@%sm5_0
                   (store base64_encode_blockend@%shadow.mem.14.0_0
                          base64_encode_blockend@%codechar.0_0
                          10))
                (= base64_encode_blockend@%sub.ptr.lhs.cast_0
                   base64_encode_blockend@%incdec.ptr9_0)
                (= base64_encode_blockend@%sub.ptr.rhs.cast_0
                   base64_encode_blockend@%code_out_0)
                (= base64_encode_blockend@%sub.ptr.sub_0
                   (- base64_encode_blockend@%sub.ptr.lhs.cast_0
                      base64_encode_blockend@%sub.ptr.rhs.cast_0))
                (= base64_encode_blockend@%conv_0
                   base64_encode_blockend@%sub.ptr.sub_0))))
  (=> a!1
      (base64_encode_blockend@sw.epilog.split
        @.str_0
        base64_encode_blockend@%sm6_0
        base64_encode_blockend@%sm7_0
        base64_encode_blockend@%sm5_0
        base64_encode_blockend@%sm8_0
        base64_encode_blockend@%conv_0
        base64_encode_blockend@%code_out_0
        base64_encode_blockend@%state_in_0))))
(rule (=> (base64_encode_blockend@sw.epilog.split
      @.str_0
      base64_encode_blockend@%sm6_0
      base64_encode_blockend@%sm7_0
      base64_encode_blockend@%sm5_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%conv_0
      base64_encode_blockend@%code_out_0
      base64_encode_blockend@%state_in_0)
    (base64_encode_blockend
      true
      false
      false
      base64_encode_blockend@%sm6_0
      base64_encode_blockend@%sm7_0
      base64_encode_blockend@%sm5_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%sm8_0
      base64_encode_blockend@%code_out_0
      base64_encode_blockend@%state_in_0
      @.str_0
      base64_encode_blockend@%conv_0)))
(rule (main@entry main@%sm10_0))
(rule (=> (and (main@entry main@%sm10_0)
         true
         (= main@%sm_0 main@%sm10_0)
         (> main@%input.i_0 0)
         (> main@%output.i_0 0)
         (> main@%state.i_0 0)
         (= main@%_0_0 main@%input.i_0)
         (= main@%_1_0 main@%output.i_0)
         (= main@%_2_0 main@%state.i_0)
         (= main@%cmp.i_0 (> main@%call.i_0 (- 1)))
         (= main@%cmp4.i_0 (< main@%call.i_0 9))
         (= main@%_3_0 (and main@%cmp.i_0 main@%cmp4.i_0))
         main@%_3_0
         (= main@%cmp5.i_0 (> main@%call1.i_0 (- 1)))
         (= main@%cmp7.i_0 (< main@%call1.i_0 18))
         (= main@%_4_0 (and main@%cmp5.i_0 main@%cmp7.i_0))
         main@%_4_0
         (= main@%cmp9.i_0 (> main@%call2.i_0 (- 1)))
         (= main@%cmp11.i_0 (< main@%call2.i_0 3))
         (= main@%_5_0 (and main@%cmp9.i_0 main@%cmp11.i_0))
         main@%_5_0
         (= main@%mul.i_0 (* main@%call.i_0 54))
         (= main@%mul13.i_0 (* main@%call1.i_0 3))
         (= main@%add.i_0 (+ main@%mul.i_0 main@%mul13.i_0))
         (= main@%add14.i_0 (+ main@%add.i_0 main@%call2.i_0))
         (= main@%cmp15.i_0 (> main@%call3.i_0 (- 1)))
         (= main@%cmp17.i_0 (>= main@%add14.i_0 main@%call3.i_0))
         (= main@%_6_0 (ite main@%cmp15.i_0 main@%cmp17.i_0 false))
         main@%_6_0
         (= main@%shadow.mem.13.0_0 main@%sm11_0)
         (= main@%i.0.i_0 0))
    (main@for.cond.i @.str_0
                     main@%i.0.i_0
                     main@%input.i_0
                     main@%shadow.mem.13.0_0
                     main@%sm_0
                     main@%sm13_0
                     main@%state.i_0
                     main@%output.i_0
                     main@%sm12_0
                     main@%call3.i_0
                     main@%add14.i_0
                     main@%call.i_0
                     main@%call1.i_0
                     main@%call2.i_0)))
(rule (=> (and (main@for.cond.i @.str_0
                          main@%i.0.i_0
                          main@%input.i_0
                          main@%shadow.mem.13.0_0
                          main@%sm_0
                          main@%sm13_0
                          main@%state.i_0
                          main@%output.i_0
                          main@%sm12_0
                          main@%call3.i_0
                          main@%add14.i_0
                          main@%call.i_0
                          main@%call1.i_0
                          main@%call2.i_0)
         true
         (= main@%cmp19.i_0 (< main@%i.0.i_0 main@%add14.i_0))
         main@%cmp19.i_0)
    (main@for.body.i @.str_0
                     main@%i.0.i_0
                     main@%input.i_0
                     main@%shadow.mem.13.0_0
                     main@%sm_0
                     main@%sm13_0
                     main@%state.i_0
                     main@%output.i_0
                     main@%sm12_0
                     main@%call3.i_0
                     main@%add14.i_0
                     main@%call.i_0
                     main@%call1.i_0
                     main@%call2.i_0)))
(rule (=> (and (main@for.cond.i @.str_0
                          main@%i.0.i_0
                          main@%input.i_0
                          main@%shadow.mem.13.0_0
                          main@%sm_0
                          main@%sm13_0
                          main@%state.i_0
                          main@%output.i_0
                          main@%sm12_0
                          main@%call3.i_0
                          main@%add14.i_0
                          main@%call.i_0
                          main@%call1.i_0
                          main@%call2.i_0)
         true
         (= main@%cmp19.i_0 (< main@%i.0.i_0 main@%add14.i_0))
         (not main@%cmp19.i_0))
    (main@for.end.i @.str_0
                    main@%input.i_0
                    main@%shadow.mem.13.0_0
                    main@%sm_0
                    main@%sm13_0
                    main@%state.i_0
                    main@%output.i_0
                    main@%sm12_0
                    main@%call3.i_0
                    main@%add14.i_0
                    main@%call.i_0
                    main@%call1.i_0
                    main@%call2.i_0)))
(rule (let ((a!1 (and (main@for.body.i @.str_0
                                 main@%i.0.i_0
                                 main@%input.i_0
                                 main@%shadow.mem.13.0_0
                                 main@%sm_0
                                 main@%sm13_0
                                 main@%state.i_0
                                 main@%output.i_0
                                 main@%sm12_0
                                 main@%call3.i_0
                                 main@%add14.i_0
                                 main@%call.i_0
                                 main@%call1.i_0
                                 main@%call2.i_0)
                true
                (= main@%conv.i_0 main@%call20.i_0)
                (= main@%idxprom.i_0 main@%i.0.i_0)
                (= main@%arrayidx.i_0
                   (+ main@%input.i_0 (* 0 512) (* main@%idxprom.i_0 1)))
                (> main@%input.i_0 0)
                (= main@%sm1_0
                   (store main@%shadow.mem.13.0_0
                          main@%arrayidx.i_0
                          main@%conv.i_0))
                (= main@%inc.i_0 (+ main@%i.0.i_0 1))
                (= main@%shadow.mem.13.0_1 main@%sm1_0)
                (= main@%i.0.i_1 main@%inc.i_0))))
  (=> a!1
      (main@for.cond.i @.str_0
                       main@%i.0.i_1
                       main@%input.i_0
                       main@%shadow.mem.13.0_1
                       main@%sm_0
                       main@%sm13_0
                       main@%state.i_0
                       main@%output.i_0
                       main@%sm12_0
                       main@%call3.i_0
                       main@%add14.i_0
                       main@%call.i_0
                       main@%call1.i_0
                       main@%call2.i_0))))
(rule (let ((a!1 (= main@%arraydecay.i_0 (+ (+ main@%input.i_0 (* 0 512)) (* 0 1))))
      (a!2 (= main@%arraydecay21.i_0 (+ (+ main@%output.i_0 (* 0 704)) (* 0 1))))
      (a!3 (= main@%add.ptr.i_0
              (+ (+ main@%input.i_0 (* 0 512)) (* main@%idx.ext.i_0 1))))
      (a!4 (= main@%add.ptr26.i_0
              (+ (+ main@%output.i_0 (* 0 704)) (* main@%idx.ext25.i_0 1))))
      (a!5 (= main@%add.ptr30.i_0
              (+ (+ main@%output.i_0 (* 0 704)) (* main@%idx.ext29.i_0 1)))))
(let ((a!6 (and (main@for.end.i @.str_0
                                main@%input.i_0
                                main@%shadow.mem.13.0_0
                                main@%sm_0
                                main@%sm13_0
                                main@%state.i_0
                                main@%output.i_0
                                main@%sm12_0
                                main@%call3.i_0
                                main@%add14.i_0
                                main@%call.i_0
                                main@%call1.i_0
                                main@%call2.i_0)
                true
                (base64_init_encodestate
                  true
                  false
                  false
                  main@%sm_0
                  main@%sm13_0
                  main@%sh_0
                  main@%state.i_0)
                a!1
                (or (<= main@%input.i_0 0) (> main@%arraydecay.i_0 0))
                a!2
                (or (<= main@%output.i_0 0) (> main@%arraydecay21.i_0 0))
                (base64_encode_block
                  true
                  false
                  false
                  main@%sm_0
                  main@%shadow.mem.13.0_0
                  main@%sh2_0
                  main@%sm12_0
                  main@%sh3_0
                  main@%sh_0
                  main@%sh4_0
                  main@%arraydecay.i_0
                  main@%call3.i_0
                  main@%arraydecay21.i_0
                  main@%state.i_0
                  @.str_0
                  main@%call22.i_0)
                (= main@%idx.ext.i_0 main@%call3.i_0)
                a!3
                (= main@%sub.i_0 (- main@%add14.i_0 main@%call3.i_0))
                (= main@%idx.ext25.i_0 main@%call22.i_0)
                a!4
                (base64_encode_block
                  true
                  false
                  false
                  main@%sm_0
                  main@%sh2_0
                  main@%sh5_0
                  main@%sh3_0
                  main@%sh6_0
                  main@%sh4_0
                  main@%sh7_0
                  main@%add.ptr.i_0
                  main@%sub.i_0
                  main@%add.ptr26.i_0
                  main@%state.i_0
                  @.str_0
                  main@%call27.i_0)
                (= main@%idx.ext29.i_0 main@%call22.i_0)
                a!5
                (= main@%idx.ext31.i_0 main@%call27.i_0)
                (= main@%add.ptr32.i_0
                   (+ main@%add.ptr30.i_0 (* main@%idx.ext31.i_0 1)))
                (base64_encode_blockend
                  true
                  false
                  false
                  main@%sm_0
                  main@%sh6_0
                  main@%sh8_0
                  main@%sh7_0
                  main@%sh9_0
                  main@%add.ptr32.i_0
                  main@%state.i_0
                  @.str_0
                  main@%call33.i_0)
                (= main@%add34.i_0 (+ main@%call22.i_0 main@%call27.i_0))
                (= main@%add35.i_0 (+ main@%add34.i_0 main@%call33.i_0))
                (= main@%mul36.i_0 (* main@%call.i_0 73))
                (= main@%mul37.i_0 (* main@%call1.i_0 4))
                (= main@%add38.i_0 (+ main@%mul36.i_0 main@%mul37.i_0))
                (= main@%tobool.not.i_0 (= main@%call2.i_0 0))
                (= main@%cond.i_0 (ite main@%tobool.not.i_0 0 4))
                (= main@%add39.i_0 (+ main@%add38.i_0 main@%cond.i_0))
                (= main@%add40.i_0 (+ main@%add39.i_0 1))
                (= main@%cmp41.i_0 (= main@%add35.i_0 main@%add40.i_0))
                (and main@%cmp41.i_0 (= main@%add14.i_0 3) (= main@%call3.i_0 1)))))
  (=> a!6 main@lor.rhs.i))))
(rule (=> main@lor.rhs.i main@verifier.error))
(rule (=> main@verifier.error main@verifier.error.split))
(query main@verifier.error.split)

