; ModuleID = 'ornis_gpu_shaders_cross_crate.72f42567c1ab4090-cgu.0'
source_filename = "ornis_gpu_shaders_cross_crate.72f42567c1ab4090-cgu.0"
target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

@ornis_gpu_shader_meta_cs_main = dso_local constant [44 x i8] c"entry=cs_main;workgroup=64,1,1;uniform=0:612", align 1
@llvm.used = appending global [1 x ptr] [ptr @ornis_gpu_shader_meta_cs_main], section "llvm.metadata"

; Function Attrs: nounwind
define dso_local void @cs_main(i32 noundef %id) unnamed_addr #0 {
start:
; call ornis_gpu_shader::abi::storage_len_f32
  %_0.i9 = tail call noundef i32 @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi15storage_len_f32(i32 noundef 0, i32 noundef 1) #8
  %_61 = lshr i32 %_0.i9, 2
  %_5.not = icmp ult i32 %id, %_61
  br i1 %_5.not, label %bb3, label %bb12

bb3:                                              ; preds = %start
  %base = shl nuw i32 %id, 2
; call ornis_gpu_shader::abi::storage_read_f32
  %_0.i10 = tail call noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi16storage_read_f32(i32 noundef 0, i32 noundef 1, i32 noundef range(i32 0, -4) %base) #8
  %_14 = or disjoint i32 %base, 1
; call ornis_gpu_shader::abi::storage_read_f32
  %_0.i11 = tail call noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi16storage_read_f32(i32 noundef 0, i32 noundef 1, i32 noundef range(i32 0, -4) %_14) #8
  %_17 = or disjoint i32 %base, 2
; call ornis_gpu_shader::abi::storage_read_f32
  %_0.i12 = tail call noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi16storage_read_f32(i32 noundef 0, i32 noundef 1, i32 noundef range(i32 0, -4) %_17) #8
  %_20 = or disjoint i32 %base, 3
; call ornis_gpu_shader::abi::storage_read_f32
  %_0.i13 = tail call noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi16storage_read_f32(i32 noundef 0, i32 noundef 1, i32 noundef range(i32 0, -4) %_20) #8
; call ornis_gpu_shader::abi::uniform_field_f32
  %_0.i = tail call noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi17uniform_field_f32(i32 noundef 0, i32 noundef 0, i32 noundef 0, i32 noundef 1) #8
; call ornis_gpu_shader::abi::uniform_field_u32
  %_0.i2 = tail call noundef i32 @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi17uniform_field_u32(i32 noundef 0, i32 noundef 0, i32 noundef 0, i32 noundef 2) #8
; call ornis_gpu_wave::wave
  %waved.i = tail call noundef float @_RNvCs2XXy5W5bNz9_14ornis_gpu_wave4wave(float noundef %_0.i10, float noundef %_0.i13) #8
  %_9.i = fadd float %_0.i11, -1.000000e+00
  %_10.i = fadd float %_0.i11, 1.000000e+00
; call ornis_gpu_wave::smoothstep
  %bump.i = tail call noundef float @_RNvCs2XXy5W5bNz9_14ornis_gpu_wave10smoothstep(float noundef %_9.i, float noundef %_10.i, float noundef %_0.i12) #8
  %_13.i = fmul float %waved.i, 4.000000e+00
  %_12.i = fadd float %_13.i, 5.000000e-01
; call libm::math::floor::floorf
  %floored.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math5floor6floorf(float noundef %_12.i) #8
  %_15.i = fadd float %_0.i12, -2.500000e-01
; call libm::math::copysign::copysignf
  %signed.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math8copysign9copysignf(float noundef %bump.i, float noundef %_15.i) #8
  %0 = tail call noundef float @llvm.fabs.f32(float %_0.i12)
  %_44.not.i = icmp eq i32 %_0.i2, 0
  br i1 %_44.not.i, label %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit, label %bb2.i.preheader

bb2.i.preheader:                                  ; preds = %bb3
  %xtraiter = and i32 %_0.i2, 3
  %1 = icmp ult i32 %_0.i2, 4
  br i1 %1, label %bb2.i.epil.preheader, label %bb2.i.preheader.new

bb2.i.preheader.new:                              ; preds = %bb2.i.preheader
  %unroll_iter = and i32 %_0.i2, -4
  br label %bb2.i

bb2.i:                                            ; preds = %bb2.i, %bb2.i.preheader.new
  %total.sroa.0.06.i = phi float [ 0.000000e+00, %bb2.i.preheader.new ], [ %8, %bb2.i ]
  %i.sroa.0.05.i = phi i32 [ 0, %bb2.i.preheader.new ], [ %9, %bb2.i ]
  %niter = phi i32 [ 0, %bb2.i.preheader.new ], [ %niter.next.3, %bb2.i ]
  %_7.i = uitofp i32 %i.sroa.0.05.i to float
  %_6.i = fmul float %_0.i, %_7.i
  %2 = fadd float %total.sroa.0.06.i, %_6.i
  %3 = or disjoint i32 %i.sroa.0.05.i, 1
  %_7.i.1 = uitofp i32 %3 to float
  %_6.i.1 = fmul float %_0.i, %_7.i.1
  %4 = fadd float %2, %_6.i.1
  %5 = or disjoint i32 %i.sroa.0.05.i, 2
  %_7.i.2 = uitofp i32 %5 to float
  %_6.i.2 = fmul float %_0.i, %_7.i.2
  %6 = fadd float %4, %_6.i.2
  %7 = or disjoint i32 %i.sroa.0.05.i, 3
  %_7.i.3 = uitofp i32 %7 to float
  %_6.i.3 = fmul float %_0.i, %_7.i.3
  %8 = fadd float %6, %_6.i.3
  %9 = add nuw i32 %i.sroa.0.05.i, 4
  %niter.next.3 = add i32 %niter, 4
  %niter.ncmp.3 = icmp eq i32 %niter.next.3, %unroll_iter
  br i1 %niter.ncmp.3, label %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa, label %bb2.i

_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa: ; preds = %bb2.i
  %lcmp.mod.not = icmp eq i32 %xtraiter, 0
  br i1 %lcmp.mod.not, label %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit, label %bb2.i.epil.preheader

bb2.i.epil.preheader:                             ; preds = %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa, %bb2.i.preheader
  %total.sroa.0.06.i.epil.init = phi float [ 0.000000e+00, %bb2.i.preheader ], [ %8, %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa ]
  %i.sroa.0.05.i.epil.init = phi i32 [ 0, %bb2.i.preheader ], [ %9, %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa ]
  %lcmp.mod30 = icmp ne i32 %xtraiter, 0
  tail call void @llvm.assume(i1 %lcmp.mod30)
  br label %bb2.i.epil

bb2.i.epil:                                       ; preds = %bb2.i.epil, %bb2.i.epil.preheader
  %total.sroa.0.06.i.epil = phi float [ %10, %bb2.i.epil ], [ %total.sroa.0.06.i.epil.init, %bb2.i.epil.preheader ]
  %i.sroa.0.05.i.epil = phi i32 [ %11, %bb2.i.epil ], [ %i.sroa.0.05.i.epil.init, %bb2.i.epil.preheader ]
  %epil.iter = phi i32 [ %epil.iter.next, %bb2.i.epil ], [ 0, %bb2.i.epil.preheader ]
  %_7.i.epil = uitofp i32 %i.sroa.0.05.i.epil to float
  %_6.i.epil = fmul float %_0.i, %_7.i.epil
  %10 = fadd float %total.sroa.0.06.i.epil, %_6.i.epil
  %11 = add nuw i32 %i.sroa.0.05.i.epil, 1
  %epil.iter.next = add i32 %epil.iter, 1
  %epil.iter.cmp.not = icmp eq i32 %epil.iter.next, %xtraiter
  br i1 %epil.iter.cmp.not, label %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit, label %bb2.i.epil, !llvm.loop !2

_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit: ; preds = %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa, %bb2.i.epil, %bb3
  %total.sroa.0.0.lcssa.i = phi float [ 0.000000e+00, %bb3 ], [ %8, %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit.loopexit.unr-lcssa ], [ %10, %bb2.i.epil ]
  %angle.i = fmul float %waved.i, 5.000000e-01
; call libm::math::sinf::sinf
  %_21.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4sinf4sinf(float noundef %angle.i) #8
; call libm::math::cosf::cosf
  %_22.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4cosf4cosf(float noundef %angle.i) #8
  %_20.i = fadd float %_21.i, %_22.i
; call libm::math::tanf::tanf
  %_23.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4tanf4tanf(float noundef %angle.i) #8
  %trig.i = fadd float %_20.i, %_23.i
  %domain.i = fadd float %0, 2.000000e+00
; call libm::math::expf::expf
  %growth.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4expf4expf(float noundef %_0.i13) #8
  %12 = bitcast float %domain.i to i32
  %13 = icmp sgt i32 %12, -1
  %or.cond.i = icmp sgt i32 %12, 8388607
  br i1 %or.cond.i, label %bb9.i, label %bb4.i

bb9.i:                                            ; preds = %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit
  %_16.i = icmp ugt i32 %12, 2139095039
  br i1 %_16.i, label %_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit, label %bb11.i

bb11.i:                                           ; preds = %bb9.i
  %14 = icmp eq i32 %12, 1065353216
  br i1 %14, label %_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit, label %bb14.i

bb14.i:                                           ; preds = %bb8.i, %bb11.i
  %ix.sroa.0.0.i = phi i32 [ %23, %bb8.i ], [ %12, %bb11.i ]
  %k.sroa.0.0.i = phi i32 [ -152, %bb8.i ], [ -127, %bb11.i ]
  %15 = add i32 %ix.sroa.0.0.i, 4913933
  %_21.i15 = lshr i32 %15, 23
  %16 = add nsw i32 %_21.i15, %k.sroa.0.0.i
  %_23.i16 = and i32 %15, 8388607
  %17 = add nuw nsw i32 %_23.i16, 1060439283
  %18 = bitcast i32 %17 to float
  %f.i = fadd float %18, -1.000000e+00
  %_26.i = fadd float %f.i, 2.000000e+00
  %s.i = fdiv float %f.i, %_26.i
  %z.i = fmul float %s.i, %s.i
  %w.i = fmul float %z.i, %z.i
  %_31.i17 = fmul float %w.i, 0x3FCF13C4C0000000
  %_30.i18 = fadd float %_31.i17, 0x3FD999C260000000
  %t1.i = fmul float %w.i, %_30.i18
  %_34.i = fmul float %w.i, 0x3FD23D3DC0000000
  %_33.i19 = fadd float %_34.i, 0x3FE5555540000000
  %t2.i = fmul float %z.i, %_33.i19
  %r.i = fadd float %t2.i, %t1.i
  %_37.i20 = fmul float %f.i, 5.000000e-01
  %hfsq.i = fmul float %f.i, %_37.i20
  %dk.i = sitofp i32 %16 to float
  %_43.i21 = fadd float %hfsq.i, %r.i
  %_42.i22 = fmul float %s.i, %_43.i21
  %_44.i23 = fmul float %dk.i, 0x3EE2FEFA20000000
  %_41.i24 = fadd float %_44.i23, %_42.i22
  %_40.i25 = fsub float %_41.i24, %hfsq.i
  %_39.i26 = fadd float %f.i, %_40.i25
  %_45.i27 = fmul float %dk.i, 0x3FE62E3000000000
  %19 = fadd float %_45.i27, %_39.i26
  br label %_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit

bb4.i:                                            ; preds = %_RNvCs2XXy5W5bNz9_14ornis_gpu_wave12weighted_sum.exit
  %20 = fcmp oeq float %domain.i, 0.000000e+00
  br i1 %20, label %bb5.i, label %bb6.i

bb5.i:                                            ; preds = %bb4.i
  %_10.i28 = fmul float %domain.i, %domain.i
  %21 = fdiv float -1.000000e+00, %_10.i28
  br label %_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit

bb6.i:                                            ; preds = %bb4.i
  br i1 %13, label %bb8.i, label %bb7.i

bb8.i:                                            ; preds = %bb6.i
  %22 = fmul float %domain.i, 0x4180000000000000
  %23 = bitcast float %22 to i32
  br label %bb14.i

bb7.i:                                            ; preds = %bb6.i
  %_13.i14 = fsub float %domain.i, %domain.i
  %24 = fdiv float %_13.i14, 0.000000e+00
  br label %_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit

_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit:  ; preds = %bb9.i, %bb11.i, %bb14.i, %bb5.i, %bb7.i
  %_0.sroa.0.0.i = phi float [ %21, %bb5.i ], [ %19, %bb14.i ], [ %24, %bb7.i ], [ %domain.i, %bb9.i ], [ 0.000000e+00, %bb11.i ]
; call libm::math::sqrt::sqrtf
  %root.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4sqrt5sqrtf(float noundef %domain.i) #8
; call libm::math::powf::powf
  %power.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4powf4powf(float noundef %root.i, float noundef 5.000000e-01) #8
  %_30.i = fneg float %domain.i
  %_31.i = uitofp i32 %_0.i2 to float
; call libm::math::powf::powf
  %negative_power.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4powf4powf(float noundef %_30.i, float noundef %_31.i) #8
  %_33.i = fadd float %_0.i10, 3.000000e+00
; call libm::math::atan2f::atan2f
  %direction.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math6atan2f6atan2f(float noundef %_0.i11, float noundef %_33.i) #8
  %_35.i = fadd float %_13.i, 1.000000e+00
; call libm::math::fmod::fmodf
  %wrap.i = tail call noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4fmod5fmodf(float noundef %_35.i, float noundef 2.000000e+00) #8
  %_46.i = fadd float %floored.i, %signed.i
  %_45.i = fadd float %0, %_46.i
  %_44.i = fadd float %_45.i, %total.sroa.0.0.lcssa.i
  %_43.i = fadd float %_44.i, %trig.i
  %_42.i = fadd float %growth.i, %_43.i
  %_41.i = fadd float %_42.i, %_0.sroa.0.0.i
  %_40.i = fadd float %_41.i, %root.i
  %_39.i = fadd float %_40.i, %power.i
  %_38.i = fadd float %_39.i, %negative_power.i
  %_37.i = fadd float %_38.i, %direction.i
  %_0.i3 = fadd float %_37.i, %wrap.i
; call ornis_gpu_shader::abi::storage_write_f32
  tail call void @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi17storage_write_f32(i32 noundef 0, i32 noundef 2, i32 noundef range(i32 0, 1073741823) %id, float noundef %_0.i3) #8
  br label %bb12

bb12:                                             ; preds = %start, %_RNvNtNtCs2xIMOK3TZhz_4libm4math4logf4logf.exit
  ret void
}

; ornis_gpu_shader::abi::uniform_field_f32
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi17uniform_field_f32(i32 noundef, i32 noundef, i32 noundef, i32 noundef) unnamed_addr #1

; ornis_gpu_shader::abi::uniform_field_u32
; Function Attrs: nounwind
declare dso_local noundef i32 @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi17uniform_field_u32(i32 noundef, i32 noundef, i32 noundef, i32 noundef) unnamed_addr #2

; ornis_gpu_wave::wave
; Function Attrs: nounwind
declare dso_local noundef float @_RNvCs2XXy5W5bNz9_14ornis_gpu_wave4wave(float noundef, float noundef) unnamed_addr #0

; ornis_gpu_wave::smoothstep
; Function Attrs: nounwind
declare dso_local noundef float @_RNvCs2XXy5W5bNz9_14ornis_gpu_wave10smoothstep(float noundef, float noundef, float noundef) unnamed_addr #0

; libm::math::floor::floorf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math5floor6floorf(float noundef) unnamed_addr #0

; libm::math::copysign::copysignf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math8copysign9copysignf(float noundef, float noundef) unnamed_addr #0

; libm::math::sinf::sinf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4sinf4sinf(float noundef) unnamed_addr #0

; libm::math::cosf::cosf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4cosf4cosf(float noundef) unnamed_addr #0

; libm::math::tanf::tanf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4tanf4tanf(float noundef) unnamed_addr #0

; libm::math::expf::expf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4expf4expf(float noundef) unnamed_addr #0

; libm::math::sqrt::sqrtf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4sqrt5sqrtf(float noundef) unnamed_addr #0

; libm::math::powf::powf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4powf4powf(float noundef, float noundef) unnamed_addr #0

; libm::math::atan2f::atan2f
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math6atan2f6atan2f(float noundef, float noundef) unnamed_addr #0

; libm::math::fmod::fmodf
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtNtCs2xIMOK3TZhz_4libm4math4fmod5fmodf(float noundef, float noundef) unnamed_addr #0

; ornis_gpu_shader::abi::storage_len_f32
; Function Attrs: nounwind
declare dso_local noundef i32 @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi15storage_len_f32(i32 noundef, i32 noundef) unnamed_addr #3

; ornis_gpu_shader::abi::storage_write_f32
; Function Attrs: nounwind
declare dso_local void @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi17storage_write_f32(i32 noundef, i32 noundef, i32 noundef, float noundef) unnamed_addr #4

; ornis_gpu_shader::abi::storage_read_f32
; Function Attrs: nounwind
declare dso_local noundef float @_RNvNtCs8cMMb0vYDj5_16ornis_gpu_shader3abi16storage_read_f32(i32 noundef, i32 noundef, i32 noundef) unnamed_addr #5

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.fabs.f32(float) #6

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: write)
declare void @llvm.assume(i1 noundef) #7

attributes #0 = { nounwind "target-cpu"="mvp" }
attributes #1 = { nounwind "target-cpu"="mvp" "wasm-import-module"="ornis_gpu" "wasm-import-name"="uniform_field_f32" }
attributes #2 = { nounwind "target-cpu"="mvp" "wasm-import-module"="ornis_gpu" "wasm-import-name"="uniform_field_u32" }
attributes #3 = { nounwind "target-cpu"="mvp" "wasm-import-module"="ornis_gpu" "wasm-import-name"="storage_len_f32" }
attributes #4 = { nounwind "target-cpu"="mvp" "wasm-import-module"="ornis_gpu" "wasm-import-name"="storage_write_f32" }
attributes #5 = { nounwind "target-cpu"="mvp" "wasm-import-module"="ornis_gpu" "wasm-import-name"="storage_read_f32" }
attributes #6 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #7 = { nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: write) }
attributes #8 = { nounwind }

!llvm.ident = !{!0}
!wasm.custom_sections = !{!1}

!0 = !{!"rustc version 1.97.1 (8bab26f4f 2026-07-14)"}
!1 = !{!"ornis_gpu.shader_meta", !"entry=cs_main;workgroup=64,1,1;uniform=0:612"}
!2 = distinct !{!2, !3}
!3 = !{!"llvm.loop.unroll.disable"}
