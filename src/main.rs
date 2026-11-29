mod network; // importation of network.rs module


fn main() {
    println!("Hello, world!");
    network::helper_network(); // explicitly calling the function from the imported module
}
