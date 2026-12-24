//! Android 系统控件与选择菜单共用的圆角背景。
use nsh::jni::{
    JNIEnv,
    errors::Result,
    objects::{JObject, JValue},
};

pub fn density(env: &mut JNIEnv<'_>, view: &JObject<'_>) -> Result<f32> {
    let resources = env
        .call_method(
            view,
            "getResources",
            "()Landroid/content/res/Resources;",
            &[],
        )?
        .l()?;
    let metrics = env
        .call_method(
            resources,
            "getDisplayMetrics",
            "()Landroid/util/DisplayMetrics;",
            &[],
        )?
        .l()?;
    env.get_field(metrics, "density", "F")?.f()
}

pub fn rounded<'a>(env: &mut JNIEnv<'a>, color: i32, radius: f32) -> Result<JObject<'a>> {
    let shape = env.new_object("android/graphics/drawable/GradientDrawable", "()V", &[])?;
    env.call_method(&shape, "setColor", "(I)V", &[JValue::Int(color)])?;
    env.call_method(&shape, "setCornerRadius", "(F)V", &[JValue::Float(radius)])?;
    Ok(shape)
}
