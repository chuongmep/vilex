use windows::Win32::Foundation::{E_FAIL, HMODULE, MAX_PATH};
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::*;
use windows_core::*;

pub const CLASS: GUID = GUID::from_u128(0x6f0f5a3e_2c0b_4b0e_9b61_7a1d5f0c8e21);
pub const PROFILE: GUID = GUID::from_u128(0x6f0f5a3e_2c0b_4b0e_9b61_7a1d5f0c8e22);
/// English (United States), which every test machine has. A real service would be Vietnamese
const LANGUAGE: u16 = 0x0409;
const CATEGORIES: [GUID; 4] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

fn class_key(rest: &str) -> HSTRING {
    HSTRING::from(format!("Software\\Classes\\CLSID\\{{{CLASS:?}}}{rest}"))
}

unsafe fn own_path() -> Result<Vec<u16>> {
    let mut module = HMODULE::default();
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    GetModuleHandleExW(flags, PCWSTR(own_path as *const u16), &mut module)?;
    let mut path = vec![0; MAX_PATH as usize];
    let len = GetModuleFileNameW(Some(module), &mut path) as usize;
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
    let name: Vec<u16> = "Vilex TSF".encode_utf16().collect();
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
        true,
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

/// Turns the service on for every program of this session
pub unsafe fn activate() -> Result<()> {
    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    let profiles: ITfInputProcessorProfileMgr =
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
    profiles.ActivateProfile(
        TF_PROFILETYPE_INPUTPROCESSOR,
        LANGUAGE,
        &CLASS,
        &PROFILE,
        HKL::default(),
        TF_IPPMF_FORSESSION | TF_IPPMF_ENABLEPROFILE | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
    )
}
