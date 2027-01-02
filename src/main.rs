mod cpu;
mod memory;
mod process;
mod system;
fn main() {
    let system_info = system::get_system_info();
    println!("==============================");
    println!("       RWATCH MONITOR");
    println!("==============================");
    println!("Operating System :{}", system_info.operating_system);
    println!("Architecture: {}", system_info.architecture);
    match cpu::get_cpu_info() {
        Ok(info) => {
            println!("CPU  :{}", info.brand);
            println!("Logical Cores :{}", info.logical_cores);
        }
        Err(error) => {
            println!("Failed to retrive CPU information :{}", error);
        }
    }
    println!("==============================");
    println!("       RWATCH CPU Memory info  Tab");
    println!("==============================");
    match memory::get_memory_info() {
        Ok(mem) => {
            println!(" Total Memory :{} GB", mem.total_ram);
            println!(" Used Memory :{}GB", mem.used_ram);
            println!(" Available Memory :{} GB", mem.available_ram);
            println!(" Total Swap :{} GB", mem.total_swap);
            println!(" Used  Swap :{} GB", mem.used_swap);
        }
        Err(error) => {
            println!("Failed to Retrive Memory Information: {}", error);
        }
    }
    println!("==============================");
    println!("       RWATCH Process info  Tab");
    println!("==============================");
    match process::get_process_info() {
        Ok(result) => {
            println!("\n========== PROCESSES ==========");
            println!("Total Processes: {}", result.len());

            for process in result.iter().take(10) {
                println!("PID:{}", process.pid);
                println!("Process Name:{}", process.name);
                println!("----------------------");
            }
        }
        Err(error) => {
            println!("Failed to Retrive Process Information:{}", error)
        }
    }
}
