use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_ai_capy_shorts_Engine_dispatch<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    cmd: JString<'local>,
    payload: JString<'local>,
) -> jstring {
    let cmd: String = match env.get_string(&cmd) {
        Ok(value) => value.into(),
        Err(_) => return std::ptr::null_mut(),
    };
    let payload: String = match env.get_string(&payload) {
        Ok(value) => value.into(),
        Err(_) => return std::ptr::null_mut(),
    };

    let response = crate::dispatch(&cmd, &payload);
    match env.new_string(response) {
        Ok(value) => value.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}
