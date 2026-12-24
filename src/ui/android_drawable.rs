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

/// 透明内容层不能充当水波纹的 alpha 遮罩。用独立的不透明形状限定按压区域。
pub fn ripple(
    env: &mut JNIEnv<'_>,
    view: &JObject<'_>,
    fill: i32,
    ink: i32,
    radius: f32,
) -> Result<()> {
    use nsh::jni::objects::JValueGen::{Int, Object};
    let content = rounded(env, fill, radius)?;
    let mask = rounded(env, -1, radius)?;
    let colors = env
        .call_static_method(
            "android/content/res/ColorStateList",
            "valueOf",
            "(I)Landroid/content/res/ColorStateList;",
            &[Int(ink)],
        )?
        .l()?;
    let background = env.new_object(
        "android/graphics/drawable/RippleDrawable",
        concat!(
            "(Landroid/content/res/ColorStateList;Landroid/graphics/drawable/Drawable;",
            "Landroid/graphics/drawable/Drawable;)V"
        ),
        &[Object(&colors), Object(&content), Object(&mask)],
    )?;
    env.call_method(
        view,
        "setBackground",
        "(Landroid/graphics/drawable/Drawable;)V",
        &[Object(&background)],
    )?;
    Ok(())
}
