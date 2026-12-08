use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_AVAILABLE_NETWORK_CONNECTED, WLAN_AVAILABLE_NETWORK_LIST, WLAN_INTERFACE_INFO_LIST,


    WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanGetAvailableNetworkList,
    WlanOpenHandle, WlanScan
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
    let mut networks = Vec::new();

    // unsafe keyword
    // its for 
    unsafe {

        // init default values for negotiated versions and client handle
        let mut negotiated_version = 0u32;
        let mut client_handle = HANDLE::default();


        // open wlan connections with negotiated version and client handle on default
        if WlanOpenHandle(2 , None , &mut negotiated_version, &mut client_handle) != 0 {
            return networks;
        }

        // enumerate wifi adapters , we set the default value to null for initialization
        let mut iface_list_ptr: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        if WlanEnumInterfaces(client_handle , None , &mut iface_list_ptr) == 0 && !iface_list_ptr.is_null() {
            let iface_count = (*iface_list_ptr).dwNumberOfItems as usize;
            let ifaces = std::slice::from_raw_parts((*iface_list_ptr).InterfaceInfo.as_ptr(), iface_count,);
      

        // read the cached available wifi networks on this wifi card
        for iface in ifaces {
            let mut net_list_ptr: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();

            if WlanGetAvailableNetworkList(client_handle, &iface.InterfaceGuid, 0 , None , &mut net_list_ptr,) == 0 && !net_list_ptr.is_null() {
                let net_count = (*net_list_ptr).dwNumberOfItems as usize; // usize is used for accessing vectors , and to make it easy we used non-data type specific pointer
                let raw_nets = std::slice::from_raw_parts((*net_list_ptr).Network.as_ptr() , net_count,);


                for net in raw_nets {
                    let len = net.dot11Ssid.uSSIDLength as usize;
                    println!("retrieved wifi!");
                    if len == 0 {
                        continue;
                    }

                    let ssid = String::from_utf8_lossy(&net.dot11Ssid.ucSSID[..len]).into_owned();

                    if !networks.iter().any(|n:&WifiNetwork| n.ssid == ssid){
                        networks.push(WifiNetwork {
                            ssid, 
                            signal_quality: net.wlanSignalQuality,
                            is_connected: (net.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED) != 0,
                        });

                        
            


                    }
                }

                WlanFreeMemory(net_list_ptr.cast());
                  }

        }

             WlanFreeMemory(iface_list_ptr.cast());

            }
                WlanCloseHandle(client_handle , None);

            
        }
        networks

    }


// trigger wifi scan on each time span ( 2s )
pub fn trigger_wifi_scan() {
    unsafe {
        let mut ver = 0u32;
        let mut handle = HANDLE::default();

        if WlanOpenHandle(2, None, &mut ver, &mut handle) != 0 {
            return;
        }

        let mut iface_list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();


        if WlanEnumInterfaces(handle,None, &mut iface_list) == 0 && !iface_list.is_null(){
            let count = (*iface_list).dwNumberOfItems as usize;
            let ifaces = std::slice::from_raw_parts((*iface_list).InterfaceInfo.as_ptr(),count);

            for iface in ifaces {

                // tells the wifi radio to actively scan all channels
                let _ = WlanScan(handle, &iface.InterfaceGuid , None , None , None);
            }

            // destructor to remove pointer form heap memory
            WlanFreeMemory(iface_list.cast());
        }

        // destructor to close the opened WLAN handle
        WlanCloseHandle(handle, None);
    }
}


