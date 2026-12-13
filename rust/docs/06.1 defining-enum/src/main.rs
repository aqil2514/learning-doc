#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State Quarter from {state:?}!");
            25
        }
    }
}

#[allow(clippy::manual_map)]
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    println!("{six:?}");
    println!("{none:?}");

    let coin_a = Coin::Quarter(UsState::Alabama);
    let coin_b = Coin::Penny;
    let coin_c = Coin::Nickel;
    let coin_d = Coin::Dime;
    let coin_e = Coin::Quarter(UsState::Alaska);

    let test_a = value_in_cents(coin_a);
    let test_b = value_in_cents(coin_b);
    let test_c = value_in_cents(coin_c);
    let test_d = value_in_cents(coin_d);
    let test_e = value_in_cents(coin_e);

    println!("Value A is {test_a}");
    println!("Value B is {test_b}");
    println!("Value C is {test_c}");
    println!("Value D is {test_d}");
    println!("Value enum is {test_e}");

    let dice_roll = 11;
    match dice_roll {
        3 => add_fancy_hat(),
        9 => remove_fancy_hat(),
        _ => (),
    }

    let config_max = Some(3u8);

    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    }

    println!("{config_max:?}")
}

fn add_fancy_hat() {
    println!("Anda dapet topi")
}

fn remove_fancy_hat() {
    println!("Anda kehilangan topi")
}
