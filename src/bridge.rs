use parking_lot::Mutex;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
pub struct SafeInsets {
    pub top: f32,
    pub bottom: f32,
}

impl Default for SafeInsets {
    fn default() -> Self {
        #[cfg(target_os = "android")]
        {
            Self { top: 38.0, bottom: 18.0 }
        }
        #[cfg(not(target_os = "android"))]
        {
            Self { top: 8.0, bottom: 8.0 }
        }
    }
}

#[derive(Debug, Clone)]
pub enum BridgeEvent {
    TextInputResult { tag: String, value: String },
    ExportMessage { msg: String },
}

static EVENTS: Mutex<VecDeque<BridgeEvent>> = Mutex::new(VecDeque::new());

pub fn push_event(ev: BridgeEvent) {
    EVENTS.lock().push_back(ev);
}

pub fn drain_events() -> Vec<BridgeEvent> {
    EVENTS.lock().drain(..).collect()
}

#[derive(Debug, Clone, Copy)]
pub enum HapticKind {
    Tick,
    Success,
    Error,
}

#[cfg(target_os = "android")]
mod imp {
    use super::{push_event, BridgeEvent, HapticKind, SafeInsets};
    use jni::objects::{JClass, JObject, JString, JValue};
    use jni::JNIEnv;
    use std::ffi::c_void;
    use std::sync::OnceLock;

    static ANDROID_HANDLES: OnceLock<(usize, usize)> = OnceLock::new();

    pub fn init_android(vm: *mut c_void, activity: *mut c_void) {
        let _ = ANDROID_HANDLES.set((vm as usize, activity as usize));
    }

    fn with_activity<R, F: FnOnce(&mut JNIEnv, &JObject) -> Result<R, jni::errors::Error>>(f: F) -> Option<R> {
        let &(vm_ptr, act_ptr) = ANDROID_HANDLES.get()?;
        if vm_ptr == 0 || act_ptr == 0 {
            return None;
        }
        let vm = unsafe { jni::JavaVM::from_raw(vm_ptr as *mut jni::sys::JavaVM) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = unsafe { JObject::from_raw(act_ptr as jni::sys::jobject) };
        let res = f(&mut env, &activity);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
        std::mem::forget(activity);
        res.ok()
    }

    pub fn safe_insets(pixels_per_point: f32) -> SafeInsets {
        let ppp = pixels_per_point.max(1.0);
        with_activity(|env, act| {
            let arr = env.call_method(act, "getSafeInsets", "()[I", &[])?.l()?;
            if arr.is_null() {
                return Ok(SafeInsets::default());
            }
            let jarr: jni::objects::JIntArray = arr.into();
            let mut buf = [0i32; 4];
            env.get_int_array_region(&jarr, 0, &mut buf)?;
            Ok(SafeInsets {
                top: (buf[0] as f32 / ppp).max(0.0),
                bottom: (buf[1] as f32 / ppp).max(0.0),
            })
        })
        .unwrap_or_default()
    }

    pub fn haptic(kind: HapticKind) {
        let code = match kind {
            HapticKind::Tick => 0,
            HapticKind::Success => 2,
            HapticKind::Error => 3,
        };
        let _ = with_activity(|env, act| {
            env.call_method(act, "performHaptic", "(I)V", &[JValue::Int(code)])?;
            Ok(())
        });
    }

    pub fn set_system_bars_dark(dark_theme: bool) {
        let _ = with_activity(|env, act| {
            env.call_method(act, "setSystemBarAppearance", "(Z)V", &[JValue::Bool(dark_theme as u8)])?;
            Ok(())
        });
    }

    pub fn open_text_prompt(tag: &str, title: &str, initial: &str, hint: &str, dark_theme: bool) {
        let _ = with_activity(|env, act| {
            let j_tag = env.new_string(tag)?;
            let j_title = env.new_string(title)?;
            let j_init = env.new_string(initial)?;
            let j_hint = env.new_string(hint)?;
            env.call_method(
                act,
                "showTextInput",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)V",
                &[
                    JValue::Object(&j_tag),
                    JValue::Object(&j_title),
                    JValue::Object(&j_init),
                    JValue::Object(&j_hint),
                    JValue::Bool(dark_theme as u8),
                ],
            )?;
            Ok(())
        });
    }

    pub fn share_text(filename: &str, mime: &str, content: &str) {
        let _ = with_activity(|env, act| {
            let j_name = env.new_string(filename)?;
            let j_mime = env.new_string(mime)?;
            let j_body = env.new_string(content)?;
            env.call_method(
                act,
                "shareAndSaveText",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                &[JValue::Object(&j_name), JValue::Object(&j_mime), JValue::Object(&j_body)],
            )?;
            Ok(())
        });
    }

    pub fn keep_data_dir() -> std::path::PathBuf {
        with_activity(|env, act| {
            let files_dir = env.call_method(act, "getFilesDirPath", "()Ljava/lang/String;", &[])?.l()?;
            let s: String = env.get_string(&JString::from(files_dir))?.into();
            Ok(std::path::PathBuf::from(s))
        })
        .unwrap_or_else(|| std::path::PathBuf::from("/data/data/com.khoroch.tracker/files"))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_khoroch_tracker_MainActivity_nativeOnTextResult(
        mut env: JNIEnv,
        _cls: JClass,
        tag: JString,
        value: JString,
    ) {
        let tag_s: String = env.get_string(&tag).map(|s| s.into()).unwrap_or_default();
        let val_s: String = env.get_string(&value).map(|s| s.into()).unwrap_or_default();
        push_event(BridgeEvent::TextInputResult { tag: tag_s, value: val_s });
    }

    #[no_mangle]
    pub extern "system" fn Java_com_khoroch_tracker_MainActivity_nativeOnExportStatus(
        mut env: JNIEnv,
        _cls: JClass,
        msg: JString,
    ) {
        let s: String = env.get_string(&msg).map(|s| s.into()).unwrap_or_default();
        push_event(BridgeEvent::ExportMessage { msg: s });
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    use super::{HapticKind, SafeInsets};
    pub fn init_android(_vm: *mut std::ffi::c_void, _activity: *mut std::ffi::c_void) {}
    pub fn safe_insets(_ppp: f32) -> SafeInsets { SafeInsets::default() }
    pub fn haptic(_kind: HapticKind) {}
    pub fn set_system_bars_dark(_dark_theme: bool) {}
    pub fn open_text_prompt(_tag: &str, _title: &str, _initial: &str, _hint: &str, _dark_theme: bool) {}
    pub fn share_text(_filename: &str, _mime: &str, _content: &str) {}
    pub fn keep_data_dir() -> std::path::PathBuf { std::env::temp_dir().join("khoroch_desktop") }
}

pub use imp::{haptic, init_android, keep_data_dir, open_text_prompt, safe_insets, set_system_bars_dark, share_text};
