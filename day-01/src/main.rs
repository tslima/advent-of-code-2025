use std::fs::File;
use std::io::prelude::*;

#[test]
fn test_01() {
    let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    assert_eq!(calc_password(input), 3);
}

fn calc_password(input: &str) -> u32 {
    let mut dial_pos:i32 = 50;
    let mut zeros:u32 = 0;

    for line in input.lines() {
        let signal:i32 = if(line.chars().nth(0).unwrap() == 'L'){1} else {-1};
        let rot:i32 = line[1..].parse().unwrap();
        dial_pos = (dial_pos + signal * rot)%100;
        if (dial_pos == 0) {
            zeros = zeros +1;
        } else {
            if dial_pos < 0 {
                dial_pos = dial_pos + 100;
            }
        }
    }
    zeros
}

#[test]
fn test_02() {
    
    let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
    assert_eq!(calc_pass_met2(input), 6);
}

#[test]
fn test_03() {
    let input = "R1000";
    assert_eq!(calc_pass_met2(input), 10);
}

fn calc_pass_met2(input: &str) -> i32 {
    let mut dial_pos:i32 = 50;
    let mut zeros:i32 = 0;

    for line in input.lines() {
        let signal:i32 = if(line.chars().nth(0).unwrap() == 'R'){1} else {-1};
        let rot:i32 = line[1..].parse().unwrap();
        zeros = zeros + rot/100;
        let app_rot = signal * rot%100;
        dial_pos = (dial_pos + app_rot);
        if((dial_pos > 100 || dial_pos < 0) && dial_pos != app_rot ) {
            zeros = zeros + 1;
        }
        dial_pos = dial_pos%100;
        if (dial_pos == 0) {
            zeros = zeros +1;
        } else {
            if dial_pos < 0 {
                dial_pos = dial_pos + 100;
            }
        }
    }
    zeros
}

fn read_file(filename: &str) -> String {
    let mut file = File::open(filename).expect("ERRO");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("ERRO");
    contents
}


fn main() {
    let contents = read_file("input.txt");
    let etapa_1 = calc_password(&contents);
    println!("Etapa 1: {}", etapa_1);
    let etapa_2 = calc_pass_met2(&contents);
    println!("Etapa 2: {}", etapa_2);
}
