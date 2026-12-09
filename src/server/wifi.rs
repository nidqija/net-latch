use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_AVAILABLE_NETWORK_CONNECTED, WLAN_AVAILABLE_NETWORK_LIST, WLAN_INTERFACE_INFO_LIST,


    WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanGetAvailableNetworkList,
    WlanOpenHandle, WlanScan
};



#[derive(Default)]
pub struct WifiNetwork {
    pub ssid : String,
    pub networkId : String,
    pub order : String,
}



pub fn move_wifi_connectivity() -> Vec<WifiNetwork>{
    return vec![]; 
}