use std::io;
enum MyRKY{
    Up{steps: i32, cost: i32},
    Dowm{steps: i32, cost: i32},
    Quit,
    None,
}

fn get_input(prompt: &str) -> i32 {
    println!("{}", prompt);
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("失敗");
    s.trim().parse().unwrap_or(0)

    
}

fn main(){
    let mut total_steps = 0;
    let mut total_cost = 0;

    loop{
    println!("方向、u,d,l,rで指定してくださいpで終了:");
    let mut cmd = String::new();
    io::stdin().read_line(&mut cmd).expect("失敗");

        let direction = match cmd.trim(){
            "u" =>{
                let s = get_input("何歩？");
                let c = s*2;
                total_steps +=  s;
                total_cost += c;
                MyRKY::Up{ steps: total_steps, cost: total_cost}
            }
            "d" =>{
                let s = get_input("何歩？");
                let c = s*2;
                total_steps +=  s;
                total_cost += c;
                MyRKY::Dowm{ steps: total_steps, cost: total_cost}            }
            "q" => MyRKY::Quit,
            _ => MyRKY::None,
        };

    match direction {
        MyRKY::Up{ steps, cost} => {
        
        println!("上に{}歩進みスタミナを{}消費します。", steps, cost);
        }
        MyRKY::Dowm{ steps, cost} => {
        println!("下に{}歩進みスタミナを{}消費します。", steps, cost);
        }        
        MyRKY::Quit => {
            println!("Exiting the program.");
            break;
        }
        MyRKY::None => println!("No valid direction provided."),

    }
    }
}