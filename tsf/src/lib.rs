//! Vilex in VS Code on Windows, as a text service (TSF). VS Code itself holds the word being typed and tells what stands
//! around it, so there is nothing to delete and type again. The desktop app carries this DLL, installs it when the user
//! asks for it, and tells it when to type. It types in every other app the way it always did.
#![cfg(windows)]
mod register;
mod service;
mod settings;
mod talk;

use register::*;
use service::Service;
use std::ffi::c_void;
use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, S_FALSE};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows_core::*;

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        id: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        if !outer.is_none() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let service: IUnknown = Service::default().into();
        unsafe { service.query(id, out).ok() }
    }

    fn LockServer(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}

#[no_mangle]
unsafe extern "system" fn DllGetClassObject(
    class: *const GUID,
    id: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if *class != CLASS {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IUnknown = Factory.into();
    factory.query(id, out)
}

/// Stays loaded: an app may still hold one of the objects
#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[no_mangle]
extern "system" fn DllRegisterServer() -> HRESULT {
    unsafe { register() }.into()
}

#[no_mangle]
extern "system" fn DllUnregisterServer() -> HRESULT {
    unsafe { unregister() }.into()
}

/// on 1: the service is there for every program of this session, 0: it is not. The result is an HRESULT
#[no_mangle]
extern "system" fn VilexActivate(on: i32) -> HRESULT {
    unsafe { activate(on != 0) }.into()
}
