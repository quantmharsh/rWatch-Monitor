mod system;
fn main() {
   let system_info=system::get_system_info();
     println!("==============================");
    println!("       RWATCH MONITOR");
    println!("==============================");
    println!("Operating System :{}" ,system_info.operating_system);
    println!("Architecture: {}" ,system_info.architecture );
}
