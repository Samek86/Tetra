//! A burst is told with a shell balloon (`IUserNotification2`).
//!
//! WinRT toast needs an AppUserModelID. Registering one would write the registry. Tetra does
//! not, so the balloon is the notice. It adds no tray icon. If the balloon cannot be created,
//! the caller draws a small window instead.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use windows::Win32::Foundation::{E_INVALIDARG, E_NOINTERFACE, POINT, S_FALSE, S_OK};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows::core::{GUID, HRESULT, IUnknown, Interface, PCWSTR};

use crate::watch::live::Shared;
use arke_core::wide;

/// Shell balloon. `false` when the COM object is missing, so the caller draws its own notice.
pub(super) fn try_show(
    generation: u64,
    current: Arc<AtomicU64>,
    title: &str,
    body: &str,
    path: &str,
    shared: &Arc<Shared>,
) -> bool {
    // SAFETY: this thread has not initialized COM yet; the matching uninitialize is below.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let started = hr.is_ok();
    let ok = balloon_show(generation, current, title, body, path, shared);
    if started {
        // SAFETY: this thread initialized COM just above.
        unsafe { CoUninitialize() };
    }
    ok
}

fn balloon_show(
    generation: u64,
    current: Arc<AtomicU64>,
    title: &str,
    body: &str,
    path: &str,
    shared: &Arc<Shared>,
) -> bool {
    let clsid = GUID::from_u128(0x0010_890e_8789_413c_adbc_48f5_b511_b3af);
    let iid = GUID::from_u128(0x2159_13cc_57eb_4fab_ab5a_e5fa_7bea_2a6c);
    // SAFETY: the class id is `IUserNotification2`'s, in-process, no outer unknown.
    let Ok(unknown) =
        (unsafe { CoCreateInstance::<_, IUnknown>(&raw const clsid, None, CLSCTX_INPROC_SERVER) })
    else {
        return false;
    };
    let raw = Interface::as_raw(&unknown);
    #[expect(
        clippy::cast_ptr_alignment,
        reason = "a COM object's first word is a pointer-aligned vtable"
    )]
    // SAFETY: `raw` is the object just created; the first word is its vtable.
    let base = unsafe { *(raw.cast::<*const IUnkVtbl>()) };
    let mut got: *mut core::ffi::c_void = std::ptr::null_mut();
    // SAFETY: `base` is that vtable.
    let qi = unsafe { (*base).qi };
    // SAFETY: `iid` is `IUserNotification2`; `got` receives the interface.
    let hr = unsafe { qi(raw, &raw const iid, &raw mut got) };
    if hr.is_err() || got.is_null() {
        return false;
    }
    #[expect(
        clippy::cast_ptr_alignment,
        reason = "a COM object's first word is a pointer-aligned vtable"
    )]
    // SAFETY: `got` is the queried interface, whose first word is its vtable.
    let vtbl = unsafe { *(got.cast::<*const BalloonVtbl>()) };
    let title_w = wide(title);
    let body_w = wide(body);
    // NIIF_INFO | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME. No custom icon, so no tray button.
    let flags = 0x91u32;
    // SAFETY: `vtbl` is the queried interface's vtable.
    let set_info = unsafe { (*vtbl).set_info };
    // SAFETY: `got` is live; both strings are NUL-terminated and outlive the call.
    let info = unsafe {
        set_info(
            got,
            PCWSTR(title_w.as_ptr()),
            PCWSTR(body_w.as_ptr()),
            flags,
        )
    };
    if info.is_err() {
        release(got);
        return false;
    }
    // SAFETY: `vtbl` is the queried interface's vtable.
    let set_retry = unsafe { (*vtbl).set_retry };
    // SAFETY: `got` is live. 8 seconds, no sound, one retry.
    let _ = unsafe { set_retry(got, 8000, 0, 1) };
    // SAFETY: `vtbl` is the queried interface's vtable.
    let set_icon = unsafe { (*vtbl).set_icon };
    // SAFETY: a null icon is the shell's info glyph and does not plant a tray button.
    let _ = unsafe { set_icon(got, HICON(std::ptr::null_mut()), PCWSTR::null()) };
    let cancel = Arc::new(AtomicBool::new(false));
    let query = QuerySink::new(generation, current, Arc::clone(&cancel));
    let click = ClickSink::new(path, Arc::clone(shared), Arc::clone(&cancel));
    // SAFETY: `vtbl` is the queried interface's vtable.
    let show = unsafe { (*vtbl).show };
    // SAFETY: `got` is live; both sinks are COM objects kept alive until `show` returns.
    let show_hr = unsafe { show(got, query.as_ptr(), 200, click.as_ptr()) };
    release(got);
    query.release_ours();
    click.release_ours();
    show_hr.is_ok()
}

fn release(pointer: *mut core::ffi::c_void) {
    if pointer.is_null() {
        return;
    }
    #[expect(
        clippy::cast_ptr_alignment,
        reason = "a COM object's first word is a pointer-aligned vtable"
    )]
    // SAFETY: `pointer` is a live COM object; the first word is its vtable.
    let vtbl = unsafe { *(pointer.cast::<*const IUnkVtbl>()) };
    // SAFETY: that vtable's Release is the object's.
    let release_fn = unsafe { (*vtbl).release };
    // SAFETY: `release_fn` is that object's Release.
    unsafe { release_fn(pointer) };
}

#[repr(C)]
struct IUnkVtbl {
    qi: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    addref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
    release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
}

#[repr(C)]
struct BalloonVtbl {
    qi: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    addref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
    release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
    set_info: unsafe extern "system" fn(*mut core::ffi::c_void, PCWSTR, PCWSTR, u32) -> HRESULT,
    set_retry: unsafe extern "system" fn(*mut core::ffi::c_void, u32, u32, u32) -> HRESULT,
    set_icon: unsafe extern "system" fn(*mut core::ffi::c_void, HICON, PCWSTR) -> HRESULT,
    show: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        u32,
        *mut core::ffi::c_void,
    ) -> HRESULT,
    play: unsafe extern "system" fn(*mut core::ffi::c_void, PCWSTR) -> HRESULT,
}

struct QuerySink {
    ptr: *mut QueryObj,
}

struct ClickSink {
    ptr: *mut ClickObj,
}

#[repr(C)]
struct QueryObj {
    vtbl: *const QueryVtbl,
    refc: AtomicU32,
    generation: u64,
    current: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
}

#[repr(C)]
struct ClickObj {
    vtbl: *const ClickVtbl,
    refc: AtomicU32,
    path: String,
    shared: Arc<Shared>,
    cancel: Arc<AtomicBool>,
}

#[repr(C)]
struct QueryVtbl {
    qi: unsafe extern "system" fn(
        *mut QueryObj,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    addref: unsafe extern "system" fn(*mut QueryObj) -> u32,
    release: unsafe extern "system" fn(*mut QueryObj) -> u32,
    query: unsafe extern "system" fn(*mut QueryObj) -> HRESULT,
}

#[repr(C)]
struct ClickVtbl {
    qi: unsafe extern "system" fn(
        *mut ClickObj,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    addref: unsafe extern "system" fn(*mut ClickObj) -> u32,
    release: unsafe extern "system" fn(*mut ClickObj) -> u32,
    balloon: unsafe extern "system" fn(*mut ClickObj, *const POINT) -> HRESULT,
    left: unsafe extern "system" fn(*mut ClickObj, *const POINT) -> HRESULT,
    menu: unsafe extern "system" fn(*mut ClickObj, *const POINT) -> HRESULT,
}

fn iid_unknown() -> GUID {
    GUID::from_u128(0x0000_0000_0000_0000_c000_0000_0000_0046)
}
fn iid_query() -> GUID {
    GUID::from_u128(0x7307_055c_b24a_486b_9f25_163e_597a_28a9)
}
fn iid_click() -> GUID {
    GUID::from_u128(0x1910_8294_0441_4aff_8013_fa0a_730b_0bea)
}

fn same_guid(left: *const GUID, right: GUID) -> bool {
    // SAFETY: a null check precedes the read.
    !left.is_null() && unsafe { *left } == right
}

impl QuerySink {
    fn new(generation: u64, current: Arc<AtomicU64>, cancel: Arc<AtomicBool>) -> Self {
        let obj = Box::new(QueryObj {
            vtbl: &QUERY_VTBL,
            refc: AtomicU32::new(1),
            generation,
            current,
            cancel,
        });
        Self {
            ptr: Box::into_raw(obj),
        }
    }

    fn as_ptr(&self) -> *mut core::ffi::c_void {
        self.ptr.cast()
    }

    fn release_ours(self) {
        // SAFETY: `ptr` is the object this sink owns.
        unsafe { query_release(self.ptr) };
        std::mem::forget(self);
    }
}

impl Drop for QuerySink {
    fn drop(&mut self) {
        // SAFETY: `ptr` is the object this sink owns.
        unsafe { query_release(self.ptr) };
    }
}

impl ClickSink {
    fn new(path: &str, shared: Arc<Shared>, cancel: Arc<AtomicBool>) -> Self {
        let obj = Box::new(ClickObj {
            vtbl: &CLICK_VTBL,
            refc: AtomicU32::new(1),
            path: path.to_owned(),
            shared,
            cancel,
        });
        Self {
            ptr: Box::into_raw(obj),
        }
    }

    fn as_ptr(&self) -> *mut core::ffi::c_void {
        self.ptr.cast()
    }

    fn release_ours(self) {
        // SAFETY: `ptr` is the object this sink owns.
        unsafe { click_release(self.ptr) };
        std::mem::forget(self);
    }
}

impl Drop for ClickSink {
    fn drop(&mut self) {
        // SAFETY: `ptr` is the object this sink owns.
        unsafe { click_release(self.ptr) };
    }
}

static QUERY_VTBL: QueryVtbl = QueryVtbl {
    qi: query_qi,
    addref: query_add,
    release: query_release,
    query: query_poll,
};
static CLICK_VTBL: ClickVtbl = ClickVtbl {
    qi: click_qi,
    addref: click_add,
    release: click_release,
    balloon: click_balloon,
    left: click_left,
    menu: click_menu,
};

/// # Safety
/// `this` is a live `QueryObj`. `out` may be null; `iid` is null or a `GUID`.
unsafe extern "system" fn query_qi(
    this: *mut QueryObj,
    iid: *const GUID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if out.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: `out` was checked non-null.
    unsafe { *out = std::ptr::null_mut() };
    if same_guid(iid, iid_unknown()) || same_guid(iid, iid_query()) {
        // SAFETY: `this` is the object the shell is querying.
        unsafe { query_add(this) };
        // SAFETY: `out` was checked non-null.
        unsafe { *out = this.cast() };
        S_OK
    } else {
        E_NOINTERFACE
    }
}

/// # Safety
/// `this` is a live `QueryObj`.
unsafe extern "system" fn query_add(this: *mut QueryObj) -> u32 {
    // SAFETY: the shell holds a live `QueryObj` for every call.
    let obj = unsafe { &*this };
    obj.refc.fetch_add(1, Ordering::SeqCst) + 1
}

/// # Safety
/// `this` is a live `QueryObj`. The last release frees it.
unsafe extern "system" fn query_release(this: *mut QueryObj) -> u32 {
    // SAFETY: the shell holds a live `QueryObj` for every call.
    let obj = unsafe { &*this };
    let left = obj.refc.fetch_sub(1, Ordering::SeqCst) - 1;
    if left == 0 {
        // SAFETY: this was the last reference; the box allocated it.
        drop(unsafe { Box::from_raw(this) });
    }
    left
}

/// # Safety
/// `this` is a live `QueryObj`.
unsafe extern "system" fn query_poll(this: *mut QueryObj) -> HRESULT {
    // SAFETY: the shell holds a live `QueryObj` for every call.
    let obj = unsafe { &*this };
    let stop =
        obj.cancel.load(Ordering::SeqCst) || obj.generation != obj.current.load(Ordering::SeqCst);
    // `S_FALSE` (1) tells the balloon to go away. A newer notice cancelled this one.
    if stop { S_FALSE } else { S_OK }
}

/// # Safety
/// `this` is a live `ClickObj`. `out` may be null; `iid` is null or a `GUID`.
unsafe extern "system" fn click_qi(
    this: *mut ClickObj,
    iid: *const GUID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if out.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: `out` was checked non-null.
    unsafe { *out = std::ptr::null_mut() };
    if same_guid(iid, iid_unknown()) || same_guid(iid, iid_click()) {
        // SAFETY: `this` is the object the shell is querying.
        unsafe { click_add(this) };
        // SAFETY: `out` was checked non-null.
        unsafe { *out = this.cast() };
        S_OK
    } else {
        E_NOINTERFACE
    }
}

/// # Safety
/// `this` is a live `ClickObj`.
unsafe extern "system" fn click_add(this: *mut ClickObj) -> u32 {
    // SAFETY: the shell holds a live `ClickObj` for every call.
    let obj = unsafe { &*this };
    obj.refc.fetch_add(1, Ordering::SeqCst) + 1
}

/// # Safety
/// `this` is a live `ClickObj`. The last release frees it.
unsafe extern "system" fn click_release(this: *mut ClickObj) -> u32 {
    // SAFETY: the shell holds a live `ClickObj` for every call.
    let obj = unsafe { &*this };
    let left = obj.refc.fetch_sub(1, Ordering::SeqCst) - 1;
    if left == 0 {
        // SAFETY: this was the last reference; the box allocated it.
        drop(unsafe { Box::from_raw(this) });
    }
    left
}

/// # Safety
/// `this` is a live `ClickObj`.
unsafe extern "system" fn click_balloon(this: *mut ClickObj, _: *const POINT) -> HRESULT {
    // SAFETY: the shell holds a live `ClickObj` for every call.
    let obj = unsafe { &*this };
    obj.cancel.store(true, Ordering::SeqCst);
    obj.shared.queue_open(obj.path.clone());
    S_FALSE
}

/// # Safety
/// `this` is a live `ClickObj`. `point` is null or a `POINT`.
unsafe extern "system" fn click_left(this: *mut ClickObj, point: *const POINT) -> HRESULT {
    // SAFETY: `this` is the object the shell clicked.
    unsafe { click_balloon(this, point) }
}

/// # Safety
/// The shell may call this with any `ClickObj`. The menu is not used.
unsafe extern "system" fn click_menu(_: *mut ClickObj, _: *const POINT) -> HRESULT {
    S_OK
}
