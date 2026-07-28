#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdatomic.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    int32_t code;
} FfiStatus;

#define FFI_STATUS_OK ((FfiStatus){0})
#define FFI_STATUS_NULL_POINTER ((FfiStatus){1})
#define FFI_STATUS_BUFFER_TOO_SMALL ((FfiStatus){2})
#define FFI_STATUS_INVALID_ARG ((FfiStatus){3})
#define FFI_STATUS_CANCELLED ((FfiStatus){4})
#define FFI_STATUS_INTERNAL_ERROR ((FfiStatus){100})

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t cap;
    uintptr_t align;
} FfiBuf_u8;

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t cap;
} FfiString;

typedef struct {
    FfiString message;
} FfiError;

typedef struct {
    const uint8_t *ptr;
    uintptr_t len;
} FfiSpan;

typedef const void *RustFutureHandle;
typedef int8_t StreamPollResult;
typedef int32_t WaitResult;
typedef void (*RustFutureContinuationCallback)(uint64_t callback_data, int8_t poll_result);
typedef void (*StreamContinuationCallback)(uint64_t callback_data, StreamPollResult result);

static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return atomic_compare_exchange_strong_explicit((_Atomic uint8_t *)state, &expected, desired, memory_order_acq_rel, memory_order_acquire);
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return atomic_exchange_explicit((_Atomic uint64_t *)slot, value, memory_order_acq_rel);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return atomic_compare_exchange_strong_explicit((_Atomic uint64_t *)slot, &expected, desired, memory_order_acq_rel, memory_order_acquire);
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return atomic_load_explicit((_Atomic uint64_t *)slot, memory_order_acquire);
}

typedef struct {
    uint64_t handle;
    const void *vtable;
} BoltFFICallbackHandle;

void boltffi_free_string(FfiString string);
void boltffi_free_buf(FfiBuf_u8 buf);
FfiBuf_u8 boltffi_buf_from_bytes(const uint8_t *ptr, uintptr_t len);
FfiBuf_u8 boltffi_buf_with_len(uintptr_t len);
FfiStatus boltffi_last_error_message(FfiString *out);
void boltffi_clear_last_error(void);
typedef int32_t ___ScanType;
#define SCAN_TYPE_ARTIFACTS ((___ScanType)0)
#define SCAN_TYPE_WEAPONS ((___ScanType)1)
#define SCAN_TYPE_CHARACTERS ((___ScanType)2)
typedef uint32_t ___ScanError;
#define SCAN_ERROR_GENERIC ((___ScanError)0)
#define SCAN_ERROR_PERMISSION ((___ScanError)1)
#define SCAN_ERROR_OCR ((___ScanError)2)
#define SCAN_ERROR_CANCELLED ((___ScanError)3)
typedef int32_t ___PlatformKey;
#define PLATFORM_KEY_ESCAPE ((___PlatformKey)0)
#define PLATFORM_KEY_CHARACTER_B ((___PlatformKey)1)
#define PLATFORM_KEY_CHARACTER_C ((___PlatformKey)2)
#define PLATFORM_KEY_CHARACTER_V ((___PlatformKey)3)
#define PLATFORM_KEY_TAB ((___PlatformKey)4)
#define PLATFORM_KEY_ENTER ((___PlatformKey)5)
typedef struct {
    void (*free)(uint64_t);
    uint64_t (*clone)(uint64_t);
    FfiBuf_u8 (*capture_screen)(uint64_t);
    void (*click_at)(uint64_t, double, double);
    void (*scroll)(uint64_t, int32_t);
    void (*key_press)(uint64_t, ___PlatformKey);
    FfiBuf_u8 (*get_screen_size)(uint64_t);
    bool (*check_cancel)(uint64_t);
} ___PlatformControlVTable;
typedef struct {
    void (*free)(uint64_t);
    uint64_t (*clone)(uint64_t);
    void (*on_progress)(uint64_t, const uint8_t *, uintptr_t, uint32_t, uint32_t);
    void (*on_error)(uint64_t, const uint8_t *, uintptr_t);
    void (*on_complete)(uint64_t, const uint8_t *, uintptr_t);
} ___ProgressCallbackVTable;
void boltffi_register_callback_genshin_scanner_bridge_platform_bridge_platform_control(const ___PlatformControlVTable *vtable);
BoltFFICallbackHandle boltffi_create_callback_genshin_scanner_bridge_platform_bridge_platform_control(uint64_t handle);
void boltffi_register_callback_genshin_scanner_bridge_platform_bridge_progress_callback(const ___ProgressCallbackVTable *vtable);
BoltFFICallbackHandle boltffi_create_callback_genshin_scanner_bridge_platform_bridge_progress_callback(uint64_t handle);

#ifdef __cplusplus
}
#endif