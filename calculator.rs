use std::io;

fn main(){
    println!("Insert the pizza radius:");

    let mut r = String::new();

    io::stdin().read_line(&mut r).expect("Failed to read line!");

    let r: f64 = r.trim().parse().expect("Please type a number!");

    let err: f64 = 0.00001;
    let mut x0: f64 = r*(2.0/3.0);
    let k: f64 = (2.0*r + (2.0*r).sin())/3.0;
    loop{ 
        let x1: f64 = x0 - ((x0 + x0.sin() - k)/(x0.cos()+1.0));

        if (x1-x0).abs() < err {
            println!("The central piece size should be {x1:.4}!");
            break;
        }

        x0 = x1;
    }
}