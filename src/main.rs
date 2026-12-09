use std::io;

fn main() {
    println!("==== Fibonacci Generator ====");
    println!("");
    
    'main_loop: loop {
        println!("Enter the position (n):");
        let mut number = String::new();

        io::stdin()
            .read_line(&mut number)
            .expect("Readline failed");

        let number : u128 = match number.trim().parse(){
            Ok(n)=>n,
            Err(_)=>{
                println!("Please enter a valid number(positive number)");
                break 'main_loop;

            }
        };
        let mut a:u128 = 0;
        let mut b:u128 = 0;

        for num in 0..=number {
            let next = a+b;
            println!("{next}");
            println!("=====================");
            if num < 1 {
                a = 1;
                b=next; 
                continue;
            }
            a=b;
            b=next;    
            
        }
        
        println!("The {number}th Fibonacci number is: {b}, press 'q' to quit");
        let mut q = String::new();

        io::stdin().read_line(&mut q).expect("Readline Failed");

        let q : char = match q.trim().parse(){
            Ok(ch)=>ch,
            Err(_) => continue
        };

        if q == 'q' {
            break;
        }

        continue;
    }
     
}


