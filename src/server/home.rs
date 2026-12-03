use std::os::windows::process::CommandExt;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WIFI::{
    WLAN_AVAILABLE_NETWORK_CONNECTED, WLAN_AVAILABLE_NETWORK_LIST, WLAN_INTERFACE_INFO_LIST,


    WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanGetAvailableNetworkList,
    WlanOpenHandle,
};


// struct to hold wifi ssid , signal quality and is connected boolean for each wifi network id
#[derive(Clone , Debug)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal_quality: u32,
    pub is_connected: bool
}




// function to get available wifi 
pub fn get_available_wifi() -> Vec<WifiNetwork>{
    let mut network = Vec::new();

    // unsafe keyword
    // its for 
    unsafe {

        // init default values for negotiated versions and client handle
        let mut negotiated_version = 0u32;
        let mut clients_handle = HANDLE::default();


        // open wlan connections with negotiated version and client handle on default
        if WlanOpenHandle(2 , None , &mut negotiated_version, &mut client_handle) != 0 {
            return networks;
        }

        // enumerate wifi adapters , we set the default value to null for initialization
        let mut iface_let_ptr: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();

        // 
        if WlanEnumInterfaces(client_handle , None , &mut iface_let_ptr) && !iface_list_ptr.is_null() {
            let iface_count = (*iface_let_ptr).dwNumberOfItems as usize;

        }

        
    }
}
