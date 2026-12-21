mod system;
mod cpu;
fn main() {
   let system_info=system::get_system_info();
     println!("==============================");
    println!("       RWATCH MONITOR");
    println!("==============================");
    println!("Operating System :{}" ,system_info.operating_system);
    println!("Architecture: {}" ,system_info.architecture );
   match cpu::get_cpu_info(){
      Ok(info)=>{
        println!("CPU  :{}",info.brand);
        println!("Logical Cores :{}",info.logical_cores);

      }
      Err(error)=>
      {
        println!("Failed to retrive CPU information :{}",error);
      }


    }
}
