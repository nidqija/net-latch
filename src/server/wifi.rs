use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_AVAILABLE_NETWORK_CONNECTED, WLAN_AVAILABLE_NETWORK_LIST, WLAN_CONNECTION_PARAMETERS, WLAN_INTERFACE_INFO_LIST, WlanCloseHandle, WlanConnect, WlanEnumInterfaces, WlanFreeMemory, WlanGetAvailableNetworkList, WlanOpenHandle, WlanScan, dot11_BSS_type_any, wlan_connection_mode_profile
};

use windows::core::PCWSTR;
use std::collections::HashMap;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering,}
};

use::std::time::Instant;


use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use crate::config::whitelist::{self, load_whitelist};
use crate::server::home::get_available_wifi;



pub fn is_wifi_alive() -> bool {
    let targets : [SocketAddr; 2] = [
        SocketAddr::from(([1, 1, 1 , 1] , 53)), // cloudflare DNS , both of these are port numbers to lookup to
        SocketAddr::from(([8,8,8,8] , 53)), // google DNS backup as fallback 
    ];

    // init timeout set to 1.5 second
    let timeout = Duration::from_millis(1500);

    // iteratively check for the wifi , check if the connectivity is timed out with the default timeout value
    targets.iter()
    .any(|addr| TcpStream::connect_timeout(addr, timeout).is_ok())
}



// function to connect to wifi 
pub fn connect_to_wifi(ssid: &str) -> bool {


    // check for all ssids existed in the whitelist range
    let wide_profile : Vec<u16> = ssid.encode_utf16().chain(std::iter::once(0)).collect();
    let mut connected = false; // init the default value of connectivity


    // secftion for mutable functions and procedures
    unsafe {

        let mut ver = 0u32;// version of wifi
        let mut handle = HANDLE::default(); 


        // open the wlan handle to open a network listener in the os
        if WlanOpenHandle(2, None, &mut ver, &mut handle) != 0 {
            return false;
        }
    


    // init the interface list with null mutable value
    let mut iface_list: *mut  WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();


    // if the wlan enterfaces and interface list is not null
    // count the interface list wifi network 
    if WlanEnumInterfaces(handle, None, &mut iface_list) == 0 && !iface_list.is_null() {
        let count = (*iface_list).dwNumberOfItems as usize;

        // slice the interfaces as different params to be mapped to wlan connection params struct
        let ifaces = std::slice::from_raw_parts((*iface_list).InterfaceInfo.as_ptr(), count);


        // create a param argument that contains the wlan_conenction parameters struct and its metadata
        let params = WLAN_CONNECTION_PARAMETERS {
            wlanConnectionMode: wlan_connection_mode_profile,
            strProfile: PCWSTR(wide_profile.as_ptr()),
            pDot11Ssid: std::ptr::null_mut(),
            pDesiredBssidList: std::ptr::null_mut(),
            dot11BssType: dot11_BSS_type_any,
            dwFlags: 0,
        };

        // for all in interfaces existed, connect to network that 
        for iface in ifaces {
            if WlanConnect(handle, &iface.InterfaceGuid, &params, None) == 0 {
                connected = true;
                break;
            }
        }
        
     // free memory after the function is done
      WlanFreeMemory(iface_list.cast());

    }

    //close the connection handle of wlan accessor
    WlanCloseHandle(handle, None);

    }

    // return connected values
    connected
}


// background worker function to check for wifi connectivity and perform incident responds to auto connect another network provider
pub fn start_auto_failover(auto_switch_enabled: Arc<AtomicBool>){

    // start a separate window background to avoid stalling the UI progression
    std::thread::spawn(move || {

        // init fail strict in 32 bit
        let mut fail_streak = 0u32;

        // create hash maps for cooldowns of network ssid and timer
        let mut cooldowns : HashMap<String , Instant> = HashMap::new();

        // init cooldown duration to 1 minute
        let cooldown_duration = Duration::from_secs(60);

        loop {
            std::thread::sleep(Duration::from_secs(3));

            if !auto_switch_enabled.load(Ordering::Relaxed){
                fail_streak = 0;
                continue;
            }


            if is_wifi_alive() {
                fail_streak = 0;
                continue;
            }

            fail_streak += 1;
            
            println!("Wifi checked faild ({fail_streak}/2)");


            if fail_streak < 2 {
                continue;
            }

            fail_streak = 0;

            let available = get_available_wifi();
            let whitelist = load_whitelist();

            if let Some(current) = available.iter().find(|n| n.is_connected){
                println!("Marking '{}' on 60s cooldown" , current.ssid);

                // we clone this ssid to be used in hash maps
                cooldowns.insert(current.ssid.clone(), Instant::now());
            }

            let next_target = whitelist.iter().find(|ssid| {

                // check for wifi that is in range with our current ip location in the whitelist and not on cooldown
                let in_range = available.iter().any(|n| &n.ssid == *ssid && !n.is_connected);
                let on_cooldown = cooldowns.get(*ssid).is_some_and(|t| t.elapsed() < cooldown_duration);
                in_range && !on_cooldown 
            });


            // auto mount to the backup wifi list in queue with whitelist 
            if let Some(target_ssid) = next_target {
                println!("Auto switching to backup wifi: {target_ssid}");

                // start a connection to connect to the backup wifi in whitelist 
                if connect_to_wifi(target_ssid){
                    std::thread::sleep(Duration::from_secs(8));
                } else {

                    // if passed the limit of 8 seconds, start a cooldown to avoid false disconnection
                    // and restart the list from the top again for reconnecting
                    println!("Failed to connect to '{target_ssid}' , cooling down for 60s");
                    cooldowns.insert(target_ssid.clone(), Instant::now());

                }
            } else {
                  println!("No backup whitelisted WIFI available in range right now")  
            }
        }

    });
}















