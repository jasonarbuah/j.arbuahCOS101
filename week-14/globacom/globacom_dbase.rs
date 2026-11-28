use std::fs;
use std::io;

fn administrator() {
    let files = [
        "project_tb.sql",
        "staff_tb.sql",
        "customer_tb.sql",
        "dataplan_tb.sql",
    ];

    println!("\nDATABASE: globacom_dbase");

    for file in files {
        println!("\n{}", file);

        let content = fs::read_to_string(file)
            .unwrap_or("Could not read file".to_string());

        println!("{}", content);
    }
}

fn project_manager() {
    println!("\nPROJECT TABLE");

    let content = fs::read_to_string("project_tb.sql")
        .unwrap_or("Could not read file".to_string());

    println!("{}", content);
}

fn employee() {
    println!("\nSTAFF TABLE");

    let content = fs::read_to_string("staff_tb.sql")
        .unwrap_or("Could not read file".to_string());

    println!("{}", content);
}

fn customer() {
    println!("\nCUSTOMER TABLE");

    let content = fs::read_to_string("customer_tb.sql")
        .unwrap_or("Could not read file".to_string());

    println!("{}", content);
}

fn vendor() {
    println!("\nDATAPLAN TABLE");

    let content = fs::read_to_string("dataplan_tb.sql")
        .unwrap_or("Could not read file".to_string());

    println!("{}", content);
}

fn main() {
    let mut role = String::new();

    println!("GLOBACOM DATABASE ACCESS");
    println!("Enter your role:");
    println!("Administrator");
    println!("Project Manager");
    println!("Employee");
    println!("Customer");
    println!("Vendor");

    io::stdin()
        .read_line(&mut role)
        .expect("Failed to read input");

    let role = role.trim().to_lowercase();

    if role == "administrator" {
        administrator();
    } else if role == "project manager" {
        project_manager();
    } else if role == "employee" {
        employee();
    } else if role == "customer" {
        customer();
    } else if role == "vendor" {
        vendor();
    } else {
        println!("Invalid role selected.");
    }
}