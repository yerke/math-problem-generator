use fastrand::i32;

fn addition(min_val: i32, max_val: i32) -> String {
    let a = i32(min_val..=max_val);
    let b = i32(min_val..=max_val);
    format!("{} + {} =", a, b)
}

fn subtraction(min_val: i32, max_val: i32) -> String {
    let a = i32(min_val..=max_val);
    let b = i32(min_val..a);
    format!("{} - {} =", a, b)
}

fn main() {
    let p = addition(1, 20);
    println!("{}", p);
    let p = subtraction(2, 20);
    println!("{}", p);
}
