use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::whitelist;


#[derive(Serialize, Deserialize, Default)]

// init struct for storing networks to whitelist in vector string format
pub struct WhitelistConfig{
    pub networks: Vec<String>
}

// function to generate the file for network whitelist
fn whitelist_file_generate() -> PathBuf{
  if let Ok(appdata) = std::env::var("APPDATA"){
    PathBuf::from(appdata).join("netlatch").join("whitelist.toml")
  } else {
    PathBuf::from("whitelist.toml")
  }
}



// function to load the whitelist file path to write the data into the file
pub fn load_whitelist() -> Vec<String> {
    let path = whitelist_file_generate();
    

    // read the content in the file and init a new vector object
    let Ok(contents) = fs::read_to_string(path) else {
        return Vec::new();
    };

    toml::from_str::<WhitelistConfig>(&contents).map(|cfg| cfg.networks).unwrap_or_default()

}






// function to save whitelist vector into the file
pub fn save_whitelist(networks: &[String]){

    // call the path
    let path = whitelist_file_generate();

    // if the filepath has a parent, create the directory on the parent path
    if let Some(parent ) = path.parent(){
        let _ = fs::create_dir_all(parent);
    }

    // init the whitelist config list to vector
    let config = WhitelistConfig {
        networks: networks.to_vec()
    };

    for network in networks {
        println!("network: {}" , network);
    }


    // convert the network vector to string and write in toml file
    if let Ok(toml_text) = toml::to_string_pretty(&config){
        let _ = fs::write(path, toml_text);
    }
}