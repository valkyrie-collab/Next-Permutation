use std::{
    io::{
        self,
        Write,
    }
};

fn next_permutation(arr: &mut [i32]) {
    let mut pivot_idx: usize = 0;
    let size: usize = arr.len();
    let mut pos_permute: bool = false;

    if size == 1 {
        return;
    }

    for xi in 1..=size {
        let xbi: usize = size - xi;

        if arr[xbi] > arr[xbi - 1] {
            pivot_idx = xbi - 1;
            break;
        }

        if (xbi - 1) == 0 {
            break;
        }
    }

    for xi in 1..=size {
        let xbi: usize = size - xi;

        if arr[xbi] > arr[pivot_idx] {
            let temp: i32 = arr[xbi];
            arr[xbi] = arr[pivot_idx];
            arr[pivot_idx] = temp;

            pos_permute = true;
            break;
        }

    }

    if !pos_permute {
        let mut x: usize = 0;
        let mut y: usize = size - 1;

        while x < y {
            let temp: i32 = arr[x];
            arr[x] = arr[y];
            arr[y] = temp;

            x += 1;
            y -= 1;
        }

        return;
    }

    arr[(pivot_idx + 1)..].reverse();
}

fn main() {
    // print!("Enter the size of the array: ");
    // io::stdout().flush().unwrap();

    // let mut buf: String = String::new();
    // io::stdin().read_line(&mut buf).unwrap();

    // let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    // let mut arr: Vec<i32> = vec![0; size];

    // println!("Enter the value elements of array bellow");

    // for xi in 0..size {
    //     buf.clear();
    //     io::stdin().read_line(&mut buf).unwrap();

    //     let element: i32 = if let Ok(xb) = buf.trim().parse() {xb} else {0};

    //     arr[xi] = element;
    // }

    let mut arr: Vec<i32> = vec![1, 3, 2];

    println!("Before Next Permutation: {:?}", arr);

    next_permutation(&mut arr);

    println!("After Next Permutation: {:?}", arr)
}
