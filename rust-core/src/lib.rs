mod analyzer;
mod subtitle;
mod utils;

use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jlong, jstring};
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_rustplay_video_RustEngine_getEngineVersion<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    let version = "RustPlay Core v1.0.0 (Native Rust)";
    env.new_string(version)
        .expect("Failed to create Java string")
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_rustplay_video_RustEngine_analyzeVideoHeader<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    j_bytes: JByteArray<'local>,
    j_file_name: JString<'local>,
) -> jstring {
    let bytes: Vec<u8> = env.convert_byte_array(&j_bytes).unwrap_or_default();
    let file_name: String = match env.get_string(&j_file_name) {
        Ok(s) => s.into(),
        Err(_) => "Unknown".to_string(),
    };

    let report = analyzer::analyze_video_bytes(&bytes, &file_name);
    env.new_string(report)
        .expect("Failed to create analysis report string")
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_rustplay_video_RustEngine_findSubtitleAtTime<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    j_srt_content: JString<'local>,
    position_ms: jlong,
) -> jstring {
    let srt_content: String = match env.get_string(&j_srt_content) {
        Ok(s) => s.into(),
        Err(_) => String::new(),
    };

    let line = subtitle::find_subtitle_at(&srt_content, position_ms as i64);
    env.new_string(line)
        .expect("Failed to create subtitle string")
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_rustplay_video_RustEngine_formatDuration<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    duration_ms: jlong,
) -> jstring {
    let formatted = utils::format_duration_ms(duration_ms as i64);
    env.new_string(formatted)
        .expect("Failed to create duration string")
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_rustplay_video_RustEngine_formatFileSize<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    size_bytes: jlong,
) -> jstring {
    let formatted = utils::format_file_size(size_bytes as i64);
    env.new_string(formatted)
        .expect("Failed to create file size string")
        .into_raw()
}
