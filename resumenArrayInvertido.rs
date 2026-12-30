use std::io;
use std::convert::TryInto;

fn rev_arr(arr: &[i32]) -> [i32; 8] {
    // Write your code below
    let mut result: [i32; 8] = arr.try_into().unwrap();
    result.reverse();
       result 
}

fn main() {
    let mut input_str_arr = String::new();
    io::stdin().read_line(&mut input_str_arr).unwrap();
    let numbers: [i32; 8] = input_str_arr.trim().split(',').map(|s| s.parse::<i32>().unwrap()).collect::<Vec<i32>>().try_into().unwrap();
    let result = rev_arr(&numbers);
    println!("The reversed array is: {:?}", result);
}
