#include <jni.h>
#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>
#include <limits.h>
#include <stdlib.h>
#if defined(__ANDROID__)
#include <pthread.h>
#endif

#include "genshin-scanner-bridge.h"
static JavaVM *boltffi_jni_vm = NULL;
static jclass boltffi_jni_native_class = NULL;

#define BOLTFFI_JNI_LOCAL_FRAME_CAPACITY 64
static jint boltffi_jni_attach_current_thread(JavaVM *vm, JNIEnv **env) {
#if defined(__ANDROID__)
    return (*vm)->AttachCurrentThread(vm, env, NULL);
#else
    return (*vm)->AttachCurrentThread(vm, (void **)env, NULL);
#endif
}
#if defined(__ANDROID__)
static pthread_key_t boltffi_jni_env_key;
static pthread_once_t boltffi_jni_env_key_once = PTHREAD_ONCE_INIT;
static int boltffi_jni_env_key_status = 0;
static char boltffi_jni_tls_attached_marker;

static void boltffi_jni_android_env_destructor(void *value) {
    if (value != NULL && boltffi_jni_vm != NULL) {
        (*boltffi_jni_vm)->DetachCurrentThread(boltffi_jni_vm);
    }
}

static void boltffi_jni_android_env_key_init(void) {
    boltffi_jni_env_key_status =
        pthread_key_create(&boltffi_jni_env_key, boltffi_jni_android_env_destructor);
}

static jint boltffi_jni_android_attach_cached(JavaVM *vm, JNIEnv **env, int *attached) {
    *attached = 0;

    if (pthread_once(&boltffi_jni_env_key_once, boltffi_jni_android_env_key_init) != 0 ||
        boltffi_jni_env_key_status != 0) {
        jint result = boltffi_jni_attach_current_thread(vm, env);
        if (result == JNI_OK) {
            *attached = 1;
        }
        return result;
    }

    jint result = (*vm)->AttachCurrentThreadAsDaemon(vm, env, NULL);
    if (result != JNI_OK) {
        return result;
    }

    if (pthread_setspecific(boltffi_jni_env_key, &boltffi_jni_tls_attached_marker) != 0) {
        (*vm)->DetachCurrentThread(vm);
        *env = NULL;
        return JNI_ERR;
    }

    return JNI_OK;
}
#endif

static inline bool boltffi_jni_clear_exception(JNIEnv *env) {
    if (!(*env)->ExceptionCheck(env)) {
        return false;
    }
    (*env)->ExceptionClear(env);
    return true;
}

static void boltffi_jni_describe_load_exception(JNIEnv *env) {
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionDescribe(env);
        (*env)->ExceptionClear(env);
    }
}

static bool boltffi_jni_report_class_load_failure(JNIEnv *env, const char *message, const char *diagnostic_class_name) {
    fprintf(stderr, "BoltFFI JNI_OnLoad failed: %s '%s'\n", message, diagnostic_class_name);
    boltffi_jni_describe_load_exception(env);
    return false;
}

static bool boltffi_jni_report_static_method_load_failure(JNIEnv *env, const char *diagnostic_class_name, const char *diagnostic_method_name, const char *diagnostic_signature) {
    fprintf(stderr, "BoltFFI JNI_OnLoad failed: could not resolve static method %s.%s%s\n", diagnostic_class_name, diagnostic_method_name, diagnostic_signature);
    boltffi_jni_describe_load_exception(env);
    return false;
}

static bool boltffi_jni_lookup_global_class_with_diagnostic(JNIEnv *env, const char *lookup_class_name, const char *diagnostic_class_name, jclass *out_class) {
    *out_class = NULL;
    jclass local_class = (*env)->FindClass(env, lookup_class_name);
    if (local_class == NULL) {
        return boltffi_jni_report_class_load_failure(env, "could not find JVM class", diagnostic_class_name);
    }
    jclass global_class = (*env)->NewGlobalRef(env, local_class);
    (*env)->DeleteLocalRef(env, local_class);
    if (global_class == NULL) {
        return boltffi_jni_report_class_load_failure(env, "could not create global reference for JVM class", diagnostic_class_name);
    }
    *out_class = global_class;
    return true;
}

static bool boltffi_jni_lookup_static_method_with_diagnostic(JNIEnv *env, jclass cls, const char *diagnostic_class_name, const char *lookup_method_name, const char *diagnostic_method_name, const char *lookup_signature, const char *diagnostic_signature, jmethodID *out_method) {
    *out_method = (*env)->GetStaticMethodID(env, cls, lookup_method_name, lookup_signature);
    if (*out_method == NULL) {
        return boltffi_jni_report_static_method_load_failure(env, diagnostic_class_name, diagnostic_method_name, diagnostic_signature);
    }
    return true;
}

static inline bool boltffi_jni_enter(JNIEnv **env, int *attached) {
    if (boltffi_jni_vm == NULL) {
        return false;
    }
    *env = NULL;
    *attached = 0;
    jint env_status = (*boltffi_jni_vm)->GetEnv(boltffi_jni_vm, (void **)env, JNI_VERSION_1_6);
    if (env_status == JNI_EDETACHED) {
#if defined(__ANDROID__)
        if (boltffi_jni_android_attach_cached(boltffi_jni_vm, env, attached) != JNI_OK) {
            return false;
        }
#else
        if (boltffi_jni_attach_current_thread(boltffi_jni_vm, env) != JNI_OK) {
            return false;
        }
        *attached = 1;
#endif
    } else if (env_status != JNI_OK) {
        return false;
    }

#if defined(__ANDROID__)
    JNIEnv *callback_env = *env;
    if ((*callback_env)->PushLocalFrame(callback_env, BOLTFFI_JNI_LOCAL_FRAME_CAPACITY) != JNI_OK) {
        boltffi_jni_clear_exception(callback_env);
        if (*attached) {
            (*boltffi_jni_vm)->DetachCurrentThread(boltffi_jni_vm);
            *attached = 0;
        }
        return false;
    }
#endif

    return true;
}

static inline void boltffi_jni_exit(JNIEnv *env, int attached) {
#if defined(__ANDROID__)
    if (env != NULL) {
        (*env)->PopLocalFrame(env, NULL);
        boltffi_jni_clear_exception(env);
    }
#else
    (void)env;
#endif
    if (attached) {
        (*boltffi_jni_vm)->DetachCurrentThread(boltffi_jni_vm);
    }
}

static void boltffi_jni_throw_runtime(JNIEnv *env, const char *message) {
    jclass exception_class = (*env)->FindClass(env, "java/lang/RuntimeException");
    if (exception_class == NULL) {
        return;
    }
    (*env)->ThrowNew(env, exception_class, message);
    (*env)->DeleteLocalRef(env, exception_class);
}

static void boltffi_jni_throw_illegal_argument(JNIEnv *env, const char *message) {
    jclass exception_class = (*env)->FindClass(env, "java/lang/IllegalArgumentException");
    if (exception_class == NULL) {
        return;
    }
    (*env)->ThrowNew(env, exception_class, message);
    (*env)->DeleteLocalRef(env, exception_class);
}

static jbyteArray boltffi_jni_buffer_to_byte_array(JNIEnv *env, FfiBuf_u8 buffer) {
    if (buffer.ptr == NULL) {
        if (buffer.len != 0) {
            boltffi_jni_throw_runtime(env, "BoltFFI buffer pointer was null with non-zero length");
            return NULL;
        }
        return (*env)->NewByteArray(env, 0);
    }
    if (buffer.len > (uintptr_t)INT32_MAX) {
        boltffi_free_buf(buffer);
        boltffi_jni_throw_runtime(env, "BoltFFI buffer too large for Java byte array");
        return NULL;
    }
    jbyteArray array = (*env)->NewByteArray(env, (jsize)buffer.len);
    if (array == NULL) {
        boltffi_free_buf(buffer);
        return NULL;
    }
    (*env)->SetByteArrayRegion(env, array, 0, (jsize)buffer.len, (const jbyte *)buffer.ptr);
    boltffi_free_buf(buffer);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->DeleteLocalRef(env, array);
        return NULL;
    }
    return array;
}

static inline jbyteArray boltffi_jni_bytes_to_byte_array(JNIEnv *env, const uint8_t *bytes, uintptr_t len) {
    if (bytes == NULL && len != 0) {
        boltffi_jni_throw_runtime(env, "BoltFFI byte slice pointer was null with non-zero length");
        return NULL;
    }
    if (len > (uintptr_t)INT32_MAX) {
        boltffi_jni_throw_runtime(env, "BoltFFI byte slice too large for Java byte array");
        return NULL;
    }
    jbyteArray array = (*env)->NewByteArray(env, (jsize)len);
    if (array == NULL) {
        return NULL;
    }
    if (len != 0) {
        (*env)->SetByteArrayRegion(env, array, 0, (jsize)len, (const jbyte *)bytes);
    }
    return array;
}

static inline FfiBuf_u8 boltffi_jni_byte_array_to_buffer(JNIEnv *env, jbyteArray array) {
    FfiBuf_u8 empty = {0};
    if (array == NULL) {
        boltffi_jni_throw_runtime(env, "BoltFFI byte array return was null");
        return empty;
    }
    jsize len = (*env)->GetArrayLength(env, array);
    if (len == 0) {
        return empty;
    }
    FfiBuf_u8 buffer = boltffi_buf_with_len((uintptr_t)len);
    if (buffer.ptr == NULL) {
        boltffi_jni_throw_runtime(env, "failed to allocate BoltFFI byte array return");
        return empty;
    }
    (*env)->GetByteArrayRegion(env, array, 0, len, (jbyte *)buffer.ptr);
    return buffer;
}

static jclass g____PlatformControlVTable_class = NULL;
static jmethodID g____PlatformControlVTable_free_method = NULL;
static jmethodID g____PlatformControlVTable_clone_method = NULL;
static jmethodID g____PlatformControlVTable_capture_screen_method = NULL;
static jmethodID g____PlatformControlVTable_click_at_method = NULL;
static jmethodID g____PlatformControlVTable_scroll_method = NULL;
static jmethodID g____PlatformControlVTable_key_press_method = NULL;
static jmethodID g____PlatformControlVTable_get_screen_size_method = NULL;
static jmethodID g____PlatformControlVTable_check_cancel_method = NULL;

static void ___PlatformControlVTable_free(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;
    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }
    (*env)->CallStaticVoidMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_free_method, (jlong)handle);
    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);
}

static uint64_t ___PlatformControlVTable_clone(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;
    if (!boltffi_jni_enter(&env, &attached)) {
        return 0;
    }
    jlong result = (*env)->CallStaticLongMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_clone_method, (jlong)handle);
    if (boltffi_jni_clear_exception(env)) {
        boltffi_jni_exit(env, attached);
        return 0;
    }
    boltffi_jni_exit(env, attached);
    return (uint64_t)result;
}

static FfiBuf_u8 ___PlatformControlVTable_capture_screen(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;

    if (!boltffi_jni_enter(&env, &attached)) {
        return (FfiBuf_u8){0};
    }

    jbyteArray __boltffi_return_array = (jbyteArray)(*env)->CallStaticObjectMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_capture_screen_method, (jlong)handle);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    FfiBuf_u8 result = boltffi_jni_byte_array_to_buffer(env, __boltffi_return_array);
    (*env)->DeleteLocalRef(env, __boltffi_return_array);

    boltffi_jni_exit(env, attached);
    return result;
__boltffi_fail:

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return (FfiBuf_u8){0};
}

static void ___PlatformControlVTable_click_at(uint64_t handle, double x, double y) {
    JNIEnv *env = NULL;
    int attached = 0;

    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }

    (*env)->CallStaticVoidMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_click_at_method, (jlong)handle, (jdouble)x, (jdouble)y);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    boltffi_jni_exit(env, attached);
    return;
__boltffi_fail:

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return;
}

static void ___PlatformControlVTable_scroll(uint64_t handle, int32_t amount) {
    JNIEnv *env = NULL;
    int attached = 0;

    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }

    (*env)->CallStaticVoidMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_scroll_method, (jlong)handle, (jint)amount);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    boltffi_jni_exit(env, attached);
    return;
__boltffi_fail:

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return;
}

static void ___PlatformControlVTable_key_press(uint64_t handle, ___PlatformKey key) {
    JNIEnv *env = NULL;
    int attached = 0;

    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }

    (*env)->CallStaticVoidMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_key_press_method, (jlong)handle, (jint)key);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    boltffi_jni_exit(env, attached);
    return;
__boltffi_fail:

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return;
}

static FfiBuf_u8 ___PlatformControlVTable_get_screen_size(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;

    if (!boltffi_jni_enter(&env, &attached)) {
        return (FfiBuf_u8){0};
    }

    jbyteArray __boltffi_return_array = (jbyteArray)(*env)->CallStaticObjectMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_get_screen_size_method, (jlong)handle);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    FfiBuf_u8 result = boltffi_jni_byte_array_to_buffer(env, __boltffi_return_array);
    (*env)->DeleteLocalRef(env, __boltffi_return_array);

    boltffi_jni_exit(env, attached);
    return result;
__boltffi_fail:

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return (FfiBuf_u8){0};
}

static bool ___PlatformControlVTable_check_cancel(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;

    if (!boltffi_jni_enter(&env, &attached)) {
        return false;
    }

    bool result = (bool)(*env)->CallStaticBooleanMethod(env, g____PlatformControlVTable_class, g____PlatformControlVTable_check_cancel_method, (jlong)handle);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    boltffi_jni_exit(env, attached);
    return result;
__boltffi_fail:

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return false;
}

static ___PlatformControlVTable g____PlatformControlVTable_vtable = {
    .free = ___PlatformControlVTable_free,
    .clone = ___PlatformControlVTable_clone,
    .capture_screen = ___PlatformControlVTable_capture_screen,
    .click_at = ___PlatformControlVTable_click_at,
    .scroll = ___PlatformControlVTable_scroll,
    .key_press = ___PlatformControlVTable_key_press,
    .get_screen_size = ___PlatformControlVTable_get_screen_size,
    .check_cancel = ___PlatformControlVTable_check_cancel,
};

static bool boltffi_jni_load____PlatformControlVTable_callbacks(JNIEnv *env) {
    if (!boltffi_jni_lookup_global_class_with_diagnostic(env, "com/genshin/scanner/rust/PlatformControlCallbacks", "com/genshin/scanner/rust/PlatformControlCallbacks", &g____PlatformControlVTable_class)) {
        return false;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "free", "free", "(J)V", "(J)V", &g____PlatformControlVTable_free_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "clone", "clone", "(J)J", "(J)J", &g____PlatformControlVTable_clone_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "capture_screen", "capture_screen", "(J)[B", "(J)[B", &g____PlatformControlVTable_capture_screen_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "click_at", "click_at", "(JDD)V", "(JDD)V", &g____PlatformControlVTable_click_at_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "scroll", "scroll", "(JI)V", "(JI)V", &g____PlatformControlVTable_scroll_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "key_press", "key_press", "(JI)V", "(JI)V", &g____PlatformControlVTable_key_press_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "get_screen_size", "get_screen_size", "(J)[B", "(J)[B", &g____PlatformControlVTable_get_screen_size_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____PlatformControlVTable_class, "com/genshin/scanner/rust/PlatformControlCallbacks", "check_cancel", "check_cancel", "(J)Z", "(J)Z", &g____PlatformControlVTable_check_cancel_method)) {
        goto fail;
    }
    boltffi_register_callback_genshin_scanner_bridge_platform_bridge_platform_control(&g____PlatformControlVTable_vtable);
    return true;
fail:
    (*env)->DeleteGlobalRef(env, g____PlatformControlVTable_class);
    g____PlatformControlVTable_class = NULL;
    return false;
}

static void boltffi_jni_unload____PlatformControlVTable_callbacks(JNIEnv *env) {
    if (g____PlatformControlVTable_class != NULL) {
        (*env)->DeleteGlobalRef(env, g____PlatformControlVTable_class);
    }
    g____PlatformControlVTable_class = NULL;
    g____PlatformControlVTable_free_method = NULL;
    g____PlatformControlVTable_clone_method = NULL;
    g____PlatformControlVTable_capture_screen_method = NULL;
    g____PlatformControlVTable_click_at_method = NULL;
    g____PlatformControlVTable_scroll_method = NULL;
    g____PlatformControlVTable_key_press_method = NULL;
    g____PlatformControlVTable_get_screen_size_method = NULL;
    g____PlatformControlVTable_check_cancel_method = NULL;
}

static jclass g____ProgressCallbackVTable_class = NULL;
static jmethodID g____ProgressCallbackVTable_free_method = NULL;
static jmethodID g____ProgressCallbackVTable_clone_method = NULL;
static jmethodID g____ProgressCallbackVTable_on_progress_method = NULL;
static jmethodID g____ProgressCallbackVTable_on_error_method = NULL;
static jmethodID g____ProgressCallbackVTable_on_complete_method = NULL;

static void ___ProgressCallbackVTable_free(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;
    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }
    (*env)->CallStaticVoidMethod(env, g____ProgressCallbackVTable_class, g____ProgressCallbackVTable_free_method, (jlong)handle);
    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);
}

static uint64_t ___ProgressCallbackVTable_clone(uint64_t handle) {
    JNIEnv *env = NULL;
    int attached = 0;
    if (!boltffi_jni_enter(&env, &attached)) {
        return 0;
    }
    jlong result = (*env)->CallStaticLongMethod(env, g____ProgressCallbackVTable_class, g____ProgressCallbackVTable_clone_method, (jlong)handle);
    if (boltffi_jni_clear_exception(env)) {
        boltffi_jni_exit(env, attached);
        return 0;
    }
    boltffi_jni_exit(env, attached);
    return (uint64_t)result;
}

static void ___ProgressCallbackVTable_on_progress(uint64_t handle, const uint8_t *stage_ptr, uintptr_t stage_len, uint32_t current, uint32_t total) {
    JNIEnv *env = NULL;
    int attached = 0;

    jbyteArray stage = NULL;
    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }

    stage = boltffi_jni_bytes_to_byte_array(env, stage_ptr, stage_len);
    if (stage == NULL) {
        goto __boltffi_fail;
    }

    (*env)->CallStaticVoidMethod(env, g____ProgressCallbackVTable_class, g____ProgressCallbackVTable_on_progress_method, (jlong)handle, stage, (jint)current, (jint)total);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    if (stage != NULL) {
        (*env)->DeleteLocalRef(env, stage);
        stage = NULL;
    }

    boltffi_jni_exit(env, attached);
    return;
__boltffi_fail:

    if (stage != NULL) {
        (*env)->DeleteLocalRef(env, stage);
        stage = NULL;
    }

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return;
}

static void ___ProgressCallbackVTable_on_error(uint64_t handle, const uint8_t *message_ptr, uintptr_t message_len) {
    JNIEnv *env = NULL;
    int attached = 0;

    jbyteArray message = NULL;
    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }

    message = boltffi_jni_bytes_to_byte_array(env, message_ptr, message_len);
    if (message == NULL) {
        goto __boltffi_fail;
    }

    (*env)->CallStaticVoidMethod(env, g____ProgressCallbackVTable_class, g____ProgressCallbackVTable_on_error_method, (jlong)handle, message);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    if (message != NULL) {
        (*env)->DeleteLocalRef(env, message);
        message = NULL;
    }

    boltffi_jni_exit(env, attached);
    return;
__boltffi_fail:

    if (message != NULL) {
        (*env)->DeleteLocalRef(env, message);
        message = NULL;
    }

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return;
}

static void ___ProgressCallbackVTable_on_complete(uint64_t handle, const uint8_t *good_json_ptr, uintptr_t good_json_len) {
    JNIEnv *env = NULL;
    int attached = 0;

    jbyteArray good_json = NULL;
    if (!boltffi_jni_enter(&env, &attached)) {
        return;
    }

    good_json = boltffi_jni_bytes_to_byte_array(env, good_json_ptr, good_json_len);
    if (good_json == NULL) {
        goto __boltffi_fail;
    }

    (*env)->CallStaticVoidMethod(env, g____ProgressCallbackVTable_class, g____ProgressCallbackVTable_on_complete_method, (jlong)handle, good_json);
    if (boltffi_jni_clear_exception(env)) {
        goto __boltffi_fail;
    }

    if (good_json != NULL) {
        (*env)->DeleteLocalRef(env, good_json);
        good_json = NULL;
    }

    boltffi_jni_exit(env, attached);
    return;
__boltffi_fail:

    if (good_json != NULL) {
        (*env)->DeleteLocalRef(env, good_json);
        good_json = NULL;
    }

    boltffi_jni_clear_exception(env);
    boltffi_jni_exit(env, attached);

    return;
}

static ___ProgressCallbackVTable g____ProgressCallbackVTable_vtable = {
    .free = ___ProgressCallbackVTable_free,
    .clone = ___ProgressCallbackVTable_clone,
    .on_progress = ___ProgressCallbackVTable_on_progress,
    .on_error = ___ProgressCallbackVTable_on_error,
    .on_complete = ___ProgressCallbackVTable_on_complete,
};

static bool boltffi_jni_load____ProgressCallbackVTable_callbacks(JNIEnv *env) {
    if (!boltffi_jni_lookup_global_class_with_diagnostic(env, "com/genshin/scanner/rust/ProgressCallbackCallbacks", "com/genshin/scanner/rust/ProgressCallbackCallbacks", &g____ProgressCallbackVTable_class)) {
        return false;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____ProgressCallbackVTable_class, "com/genshin/scanner/rust/ProgressCallbackCallbacks", "free", "free", "(J)V", "(J)V", &g____ProgressCallbackVTable_free_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____ProgressCallbackVTable_class, "com/genshin/scanner/rust/ProgressCallbackCallbacks", "clone", "clone", "(J)J", "(J)J", &g____ProgressCallbackVTable_clone_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____ProgressCallbackVTable_class, "com/genshin/scanner/rust/ProgressCallbackCallbacks", "on_progress", "on_progress", "(J[BII)V", "(J[BII)V", &g____ProgressCallbackVTable_on_progress_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____ProgressCallbackVTable_class, "com/genshin/scanner/rust/ProgressCallbackCallbacks", "on_error", "on_error", "(J[B)V", "(J[B)V", &g____ProgressCallbackVTable_on_error_method)) {
        goto fail;
    }
    if (!boltffi_jni_lookup_static_method_with_diagnostic(env, g____ProgressCallbackVTable_class, "com/genshin/scanner/rust/ProgressCallbackCallbacks", "on_complete", "on_complete", "(J[B)V", "(J[B)V", &g____ProgressCallbackVTable_on_complete_method)) {
        goto fail;
    }
    boltffi_register_callback_genshin_scanner_bridge_platform_bridge_progress_callback(&g____ProgressCallbackVTable_vtable);
    return true;
fail:
    (*env)->DeleteGlobalRef(env, g____ProgressCallbackVTable_class);
    g____ProgressCallbackVTable_class = NULL;
    return false;
}

static void boltffi_jni_unload____ProgressCallbackVTable_callbacks(JNIEnv *env) {
    if (g____ProgressCallbackVTable_class != NULL) {
        (*env)->DeleteGlobalRef(env, g____ProgressCallbackVTable_class);
    }
    g____ProgressCallbackVTable_class = NULL;
    g____ProgressCallbackVTable_free_method = NULL;
    g____ProgressCallbackVTable_clone_method = NULL;
    g____ProgressCallbackVTable_on_progress_method = NULL;
    g____ProgressCallbackVTable_on_error_method = NULL;
    g____ProgressCallbackVTable_on_complete_method = NULL;
}

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *reserved) {
    (void)reserved;
    JNIEnv *env = NULL;
    jint env_result = (*vm)->GetEnv(vm, (void **)&env, JNI_VERSION_1_6);
    if (env_result != JNI_OK) {
        fprintf(stderr, "BoltFFI JNI_OnLoad failed: GetEnv(JNI_VERSION_1_6) returned %d\n", (int)env_result);
        return JNI_ERR;
    }
    if (!boltffi_jni_lookup_global_class_with_diagnostic(env, "com/genshin/scanner/rust/Native", "com/genshin/scanner/rust/Native", &boltffi_jni_native_class)) {
        return JNI_ERR;
    }
    if (!boltffi_jni_load____PlatformControlVTable_callbacks(env)) {
        boltffi_jni_unload____PlatformControlVTable_callbacks(env);
        boltffi_jni_unload____ProgressCallbackVTable_callbacks(env);
        (*env)->DeleteGlobalRef(env, boltffi_jni_native_class);
        boltffi_jni_native_class = NULL;
        return JNI_ERR;
    }
    if (!boltffi_jni_load____ProgressCallbackVTable_callbacks(env)) {
        boltffi_jni_unload____PlatformControlVTable_callbacks(env);
        boltffi_jni_unload____ProgressCallbackVTable_callbacks(env);
        (*env)->DeleteGlobalRef(env, boltffi_jni_native_class);
        boltffi_jni_native_class = NULL;
        return JNI_ERR;
    }
    boltffi_jni_vm = vm;
    return JNI_VERSION_1_6;
}

JNIEXPORT void JNICALL JNI_OnUnload(JavaVM *vm, void *reserved) {
    (void)reserved;
    JNIEnv *env = NULL;
    if ((*vm)->GetEnv(vm, (void **)&env, JNI_VERSION_1_6) == JNI_OK) {
        boltffi_jni_unload____PlatformControlVTable_callbacks(env);
        boltffi_jni_unload____ProgressCallbackVTable_callbacks(env);
        if (boltffi_jni_native_class != NULL) {
            (*env)->DeleteGlobalRef(env, boltffi_jni_native_class);
        }
    }
    boltffi_jni_vm = NULL;
    boltffi_jni_native_class = NULL;
}
