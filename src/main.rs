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
    print!("Enter the size of the array: ");
    io::stdout().flush().unwrap();

    let mut buf: String = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let mut arr: Vec<i32> = vec![0; size];

    println!("Enter the value elements of array bellow");

    for xi in 0..size {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();

        let element: i32 = if let Ok(xb) = buf.trim().parse() {xb} else {0};

        arr[xi] = element;
    }

    // let mut arr: Vec<i32> = vec![1, 3, 2];

    println!("Before Next Permutation: {:?}", arr);

    next_permutation(&mut arr);

    println!("After Next Permutation: {:?}", arr)
}

//pivot is the first smaller number counted from backward after which next numbers are greater 
//Ex: [1, 5, 8, 4, 7, 6, 5, 3, 1] "4" is the pivot because it is smaller than both "8" and "7"
//              ^
//next check if the any other number from backward is greater than pivot if it is then swap both numbers
// Ex: [1, 5, 8, 4, 7, 6, 5, 3, 1] there "5" is greater than pivot "4" so "5" and "4" swap;
//                        ^
// new list [1, 5, 8, 5, 7, 6, 4, 3, 1] noticed "4" and "5" swapped places
//                    ^        ^
// [1, 5, 8, 5, 7, 6, 4, 3, 1] now reverse from pivot index + 1 in this case it is "index number 4" that means from
//              ^
// "7" -> "1" will be reversed and the new array will be [1, 5, 8, 5, 1, 3, 4, 6, 7]
// This will only work if there is next premutation if given is last then permutation then just reverse the given list