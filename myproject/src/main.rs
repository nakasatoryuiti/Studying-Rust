use std::io;
enum MyRKY{
    Up(i32),
    Dowm(i32),
    Quit,
    None,
}

fn main(){
    let mut total_up = 0;
    let mut total_down = 0;

    loop{
    println!("方向、u,d,l,rで指定してくださいpで終了:");

    let mut cmd = String::new();
    io::stdin()
        .read_line(&mut cmd)
        .expect("失敗");

        let direction = match cmd.trim(){
            "u" =>{
                println!("何歩？");
                let mut steps_str = String::new();
                io::stdin().read_line(&mut steps_str).expect("失敗");

                let steps: i32 = steps_str.trim().parse().unwrap_or(0);
                total_up += steps;
                MyRKY::Up(total_up)

            },
            "d" =>{
                println!("何歩？");
                let mut steps_str = String::new();
                io::stdin().read_line(&mut steps_str).expect("失敗"); 

                let steps: i32 = steps_str.trim().parse().unwrap_or(0);
                total_down += steps;
                MyRKY::Up(total_down)

            },
            "q" => MyRKY::Quit,
            _ => MyRKY::None,
        };

    match direction {
        MyRKY::Up(steps) => println!("上に{}歩進む！", steps),
        MyRKY::Dowm(dist) => println!("下に{}歩進む！", dist),
        MyRKY::Quit => {
            println!("Exiting the program.");
            break;
        },
        MyRKY::None => println!("No valid direction provided."),

    }
    }
}