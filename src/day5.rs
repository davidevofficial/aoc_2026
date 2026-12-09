
// const DAY_PART1: &str = "5";
// const DAY_PART2: &str = "5";

/// solution to the problem
pub fn solution() -> i32{

    let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|value| append_a(5, value)),
        Box::new(|value| multiply_by_a(6, value)),
        Box::new(|value| a_to_b(1, 9, value)),
        Box::new(oct),
        Box::new(|value| divide_by_a(3, value)),
        Box::new(|value| append_a(3, value)),
        Box::new(|value| multiply_by_a(7, value)),
        Box::new(bksp),
        Box::new(|value| a_to_b(0, 9, value)),
    ];
    let mut v = Vec::new();
    for _i in 0..10000{v.push(0_u32)}
    // 0 tasti
    v[0] += 1;
    // 1 tasto
    for op1 in &operations{
        let mut r = 0;
        r = op1(r);
        v[r as usize] += 1;
    }
    // 2 tasti
    for op1 in &operations{
        for op2 in &operations{
            let mut r = 0;
            r = op2(op1(r));
            v[r as usize] += 1;
        }
    }
    // 3 tasti
    for op1 in &operations{
        for op2 in &operations{
            for op3 in &operations{
                let mut r = 0;
                r = op3(op2(op1(r)));
                v[r as usize] += 1;
            }
        }
    }

    let mut res = 0;
    for (i, times) in v.iter().enumerate(){
        if times >= &1{
            res += i;
        }
    }

    return res as i32;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{

    let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|value| append_a(5, value)),
        Box::new(|value| multiply_by_a(6, value)),
        Box::new(|value| a_to_b(1, 9, value)),
        Box::new(oct),
        Box::new(|value| divide_by_a(3, value)),
        Box::new(|value| append_a(3, value)),
        Box::new(|value| multiply_by_a(7, value)),
        Box::new(bksp),
        Box::new(|value| a_to_b(0, 9, value)),
    ];
    let mut v = [0_u32;10000];
    v[0] += 1;
    count(&operations, &mut v);



    let mut res = 0;
    for (i, times) in v.iter().enumerate(){
        if times > &0{
            res += i;
        }
    }
    return res as i32;
}

fn append_a(a: i32, mut value: i32) -> i32{
    value = value * 10_i32 + a;
    return value;
}

fn multiply_by_a(a: i32, mut value: i32) -> i32{
    value = value * a;
    return value
}

fn divide_by_a(a: i32, mut value: i32) -> i32{
    value = value / a;
    return value
}

fn a_to_b(a: i32, b: i32, value: i32) -> i32{
    let mut digits = Vec::new();
    let mut n = value.clone();
    if n == 0{
        digits.push(0);
    }
    while n != 0{
        digits.push(n % 10);
        n -= n % 10;
        n /= 10;
    }
    let mut value = 0;
    for d in digits.iter().rev(){
        value *= 10;
        if d == &a{
            value += b;
        } else{
            value += d;
        }
    }
    return value
}

fn oct(value: i32) -> i32{
    let mut digits = Vec::new();
    let mut n = value.clone();
    while n != 0{
        digits.push(n % 8);
        n -= n % 8;
        n /= 8;
    }
    let mut value = 0;
    for d in digits.iter().rev(){
        value *= 10;
        value += d;
    }
    return value
}

fn bksp(mut value: i32) -> i32{
    value = value - (value % 10);
    value = value / 10;
    return value
}

// I love memoization
type Operation = Box<dyn Fn(i32) -> i32>;
fn count(operations: &Vec<Operation>, counts: &mut [u32]){
    let mut values = Vec::new();
    for o in operations{
        values.push(o(0));
    }
    while values.len() > 0{
        let mut new_values = Vec::new();
        for n in &values{
            for o in operations{
                if o(*n) < 10000{
                    if counts[o(*n) as usize] < 1{
                        new_values.push(o(*n));
                        counts[o(*n) as usize] += 1;
                    }
                }
            }
        }
        values = new_values;
    }

    // for operation in operations {
    //     let next = operation(current);
    //     if next == 0 || next > 9999{return}
    //     counts[next as usize] += 1;
    //     if counts[next as usize] > 1{return}
    //     count(&operations, next, counts);
    // }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day5() {
        let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
            Box::new(|value| append_a(9, value)),
            Box::new(|value| multiply_by_a(9, value)),
            Box::new(|value| divide_by_a(2, value)),
            Box::new(|value| a_to_b(1, 9, value)),
            Box::new(oct),
            Box::new(bksp),
        ];
        let mut v = Vec::new();
        for _i in 0..10000{v.push(0_u8)}
        // 0 tasti
        v[0] += 1;
        // 1 tasto
        for op in &operations{
            let mut r = 0;
            r = op(r);
            v[r as usize] += 1;
        }
        // 2 tasti
        for op1 in &operations{
            for op2 in &operations{
                let mut r = 0;
                r = op2(op1(r));
                v[r as usize] += 1;
            }
        }
        // 3 tasti
        for op1 in &operations{
            for op2 in &operations{
                for op3 in &operations{
                    let mut r = 0;
                    r = op3(op2(op1(r)));
                    v[r as usize] += 1;
                }
            }
        }

        let mut res = 0;
        for (i, times) in v.iter().enumerate(){
            if times >= &1{
                res += i;
            }
        }
        assert_eq!(res, 4268);

    }

    #[test]
    fn day5_part2() {
        let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
            Box::new(|value| append_a(9, value)),
            Box::new(|value| multiply_by_a(9, value)),
            Box::new(|value| divide_by_a(2, value)),
            Box::new(|value| a_to_b(1, 9, value)),
            Box::new(oct),
            Box::new(bksp),
        ];
        let mut v = [0_u32;10000];
        v[0] += 1;
        count(&operations, &mut v);



        let mut res = 0;
        for (i, times) in v.iter().enumerate(){
            if times > &0{
                res += i;
            }
        }
        assert_eq!(res, 35332647);
    }


    #[test]
    fn day5_functions(){
        {
            let mut n = 0;
            n = append_a(3, n);
            assert_eq!(3, n);
            n = append_a(3, n);
            assert_eq!(33, n);
        }
        {
            let mut n = 123;
            n = multiply_by_a(11, n);
            assert_eq!(1353, n);
        }
        {
            let mut n = 118;
            n = divide_by_a(7, n);
            assert_eq!(16, n);
            n = divide_by_a(7, n);
            assert_eq!(2, n);
        }
        {
            let mut n = 101;
            n = a_to_b(1, 8, n);
            assert_eq!(808, n);
            n = a_to_b(8, 1, n);
            assert_eq!(101, n);
            let mut n = 0;
            n = a_to_b(0, 8, n);
            assert_eq!(8, n);
        }
        {
            let mut n = 123;
            n = oct(n);
            assert_eq!(173, n);
            n = oct(n);
            assert_eq!(255, n);
        }
        {
            let mut n = 26;
            n = bksp(n);
            assert_eq!(2, n);
            n = bksp(n);
            assert_eq!(0, n);
            n = bksp(n);
            assert_eq!(0, n);
        }
    }


}