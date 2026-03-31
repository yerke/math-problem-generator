use std::fs::File;
use std::io::Write;
use fastrand::i32;

const TYPST_FILE_HEADER: &str = r#"
#set page(
  paper: "us-letter",
  columns: 3,
)

#set text(
  size: 22pt,
)

"#;

const NUMBER_OF_ELEMENTS_ON_PAGE: u8 = 48;

enum Operation {
    /// Addition problem with min and max values for operands.
    Addition(i32, i32),
    /// Subtraction problem with min and max values for operands.
    Subtraction(i32, i32),
}

fn generate_typst_file(op: &Operation) -> String {
    // Write the header.
    let mut buffer = String::from(TYPST_FILE_HEADER);

    // Iterate until we fill the page.
    for _ in 0..NUMBER_OF_ELEMENTS_ON_PAGE {
        let element = generate_element(op);
        buffer.push_str(&format!("${}$\n\n", &element));
    }

    buffer
}

fn generate_element(op: &Operation) -> String {
    match op {
        Operation::Addition(min_val, max_val) => addition(*min_val, *max_val),
        Operation::Subtraction(min_val, max_val) => subtraction(*min_val, *max_val),
    }
}

fn addition(min_val: i32, max_val: i32) -> String {
    let a = i32(min_val..=max_val);
    let b = i32(min_val..=max_val);
    let c = a + b;
    format!("{} + {} = #hide[{}]", a, b, c)
}

fn subtraction(min_val: i32, max_val: i32) -> String {
    let a = i32(min_val+1..=max_val);
    let b = i32(min_val..a);
    let c = a - b;
    format!("{} - {} = #hide[{}]", a, b, c)
}

fn main() {
    let content = generate_typst_file(&Operation::Subtraction(2, 20));
    let mut file = File::create("file.typ").unwrap();
    file.write_all(content.as_bytes()).unwrap();
    println!("Wrote content to file.typ.");
}
