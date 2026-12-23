fn is_palindrome(given: i32) -> bool {
    let gv_str: String = given.to_string();
    gv_str == gv_str.chars().rev().collect::<String>()
}

fn main() {
    let mut greatest: i32 = 0;

    for i in 100..999 {
        for j in 100..999 {
            let prod: i32 = i * j;
            if is_palindrome(prod) {
                if prod > greatest {
                    greatest = prod;
                }
            }
        }
    }

    println!("{greatest}");
}
