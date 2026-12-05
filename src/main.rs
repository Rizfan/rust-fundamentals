fn main() {
    hello("anjay");

    let num1: i32 = 900;
    let num2: i32 = 723;

    let total = total(num1, num2);

    println!("{}", total);
}

fn hello(nama: &str) {
    println!("Hello {}", nama);
}

fn total(num1: i32, num2: i32) -> i32 {
    let total = num1 + num2;
    total
}
