use rand::Rng; // 0.8.5
use std::io;
fn main() {
    // Generate random number in the range [0, 99]
    let num = rand::thread_rng().gen_range(0..=100);
    println!("{}", num);
    let mut input = String::new();
    
    println!("Enter a number");
    io::stdin().read_line(&mut input).unwrap();
    let mut guess: i32 = input.trim().parse().unwrap();
    loop {
        if guess < 0 || guess > 100 {
            println!("Number is out of range try again: ");
            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            guess = input.trim().parse().unwrap();
        }
        else if num == guess {
            println!("Congratulations!!! You have guessed the number You have won");
            break;
        }
        else {
            println!("Oops, You have guessed wrong number");
            break;
        }
    }
}
