pub(crate) type MobPartFn<'a> =
    &'a mut dyn FnMut([f32; 3], [f32; 3], f32, f32, [f32; 3], [u8; 3], [u8; 3]);
