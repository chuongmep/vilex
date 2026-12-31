use windows::Win32::Foundation::{E_FAIL, HMODULE, MAX_PATH};
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, HKL};
use windows::Win32::UI::TextServices::*;
use windows_core::*;

pub const CLASS: GUID = GUID::from_u128(0x6f0f5a3e_2c0b_4b0e_9b61_7a1d5f0c8e21);
pub const PROFILE: GUID = GUID::from_u128(0x6f0f5a3e_2c0b_4b0e_9b61_7a1d5f0c8e22);
/// English (United States). A service takes the place of a keyboard layout, so it stays away from people with any other
const LANGUAGE: u16 = 0x0409;
/// The layout US, as GetKeyboardLayout gives it
const US: usize = 0x0409_0409;
const CATEGORIES: [GUID; 4] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

fn class_key(rest: &str) -> HSTRING {
    HSTRING::from(format!("Software\\Classes\\CLSID\\{{{CLASS:?}}}{rest}"))
}

pub fn own_module() -> Result<HMODULE> {
    let mut module = HMODULE::default();
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    unsafe { GetModuleHandleExW(flags, PCWSTR(own_module as *const u16), &mut module)? };
    Ok(module)
}

pub fn own_path() -> Result<Vec<u16>> {
    let mut path = vec![0; MAX_PATH as usize];
    let len = unsafe { GetModuleFileNameW(Some(own_module()?), &mut path) } as usize;
    if len == 0 || len == path.len() {
        return Err(E_FAIL.into());
    }
    path.truncate(len);
    Ok(path)
}

unsafe fn write(key: &HSTRING, name: PCWSTR, value: &[u16]) -> Result<()> {
    let value: Vec<u16> = value.iter().copied().chain([0]).collect();
    let size = (value.len() * 2) as u32;
    let data = Some(value.as_ptr().cast());
    RegSetKeyValueW(HKEY_LOCAL_MACHINE, key, name, REG_SZ.0, data, size).ok()
}

pub unsafe fn register() -> Result<()> {
    let path = own_path()?;
    let name: Vec<u16> = "Vilex".encode_utf16().collect();
    write(&class_key(""), PCWSTR::null(), &name)?;
    let server = class_key("\\InprocServer32");
    write(&server, PCWSTR::null(), &path)?;
    let model: Vec<u16> = "Apartment".encode_utf16().collect();
    write(&server, w!("ThreadingModel"), &model)?;

    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let profiles: ITfInputProcessorProfileMgr =
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
    profiles.RegisterProfile(
        &CLASS,
        LANGUAGE,
        &PROFILE,
        &name,
        &path,
        0,
        HKL::default(),
        0,
        false,
        0,
    )?;
    let categories: ITfCategoryMgr =
        CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
    for category in CATEGORIES {
        categories.RegisterCategory(&CLASS, &category, &CLASS)?;
    }
    Ok(())
}

pub unsafe fn unregister() -> Result<()> {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let categories: ITfCategoryMgr =
        CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
    for category in CATEGORIES {
        let _ = categories.UnregisterCategory(&CLASS, &category, &CLASS);
    }
    let profiles: ITfInputProcessorProfileMgr =
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
    let _ = profiles.UnregisterProfile(&CLASS, LANGUAGE, &PROFILE, 0);
    RegDeleteTreeW(HKEY_LOCAL_MACHINE, &class_key("")).ok()
}

/// Takes the place of the keyboard layout for this session, or gives it back. The keys stay the same: the service types
/// only in VS Code, and only while the desktop app tells it to
pub unsafe fn activate(on: bool) -> Result<()> {
    let layout = GetKeyboardLayout(0);
    if layout.0 as usize & 0xffff_ffff != US {
        return Err(E_FAIL.into());
    }
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let profiles: ITfInputProcessorProfileMgr =
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
    let (kind, class, profile, layout) = if on {
        (
            TF_PROFILETYPE_INPUTPROCESSOR,
            CLASS,
            PROFILE,
            HKL::default(),
        )
    } else {
        (
            TF_PROFILETYPE_KEYBOARDLAYOUT,
            GUID::zeroed(),
            GUID::zeroed(),
            layout,
        )
    };
    let mut flags = TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE;
    if on {
        flags |= TF_IPPMF_ENABLEPROFILE;
    }
    profiles.ActivateProfile(kind, LANGUAGE, &class, &profile, layout, flags)
}
