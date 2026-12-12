use std::io;

fn main() {
    println!("==== Fibonacci Generator ====");
    println!("");
    
    loop {
        println!("Enter the position (n):");
        let mut number = String::new();
        let number : u128 = loop{
            io::stdin()
                .read_line(&mut number)
                .expect("Readline failed");

            match number.trim().parse(){
                Ok(n)=>break n,
                Err(_)=>{
                    println!("Please enter a valid number(positive number)");
                    continue;
                }
            };
        };
        
        let mut a:u128 = 0;
        let mut b:u128 = 0;
        let mut postfx = "";
        for num in 0..=number {
            let next = a+b;
            if num < 1 {
                a= a+1;
                println!("0");
                continue;
            }else{
                postfx = match num % 10 {
                    1 => {
                        if num == 11{
                            "th"
                        }else{
                            "st"
                        }
                        
                    },
                    2 => {
                        if num == 12{
                            "th"
                        }else{
                            "nd"
                        }
                        
                    }
                    3 => {
                        if num == 13{
                            "th"
                        }else{
                            "rd"
                        }
                        
                    },
                    _ => "th"
                };
                println!("{next}");
            }
            println!("=====================");
            a=b;
            b=next;    
            
        }
        println!("The {number}{postfx} Fibonacci number is: {b}, press 'q' to quit");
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


