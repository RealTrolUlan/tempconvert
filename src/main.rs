//Temperature conversion algorithm in Rust!!!
// Take temperature, and type, 3 functions, takes type and value, converts to the functions need and returns value and type

use std::io;

fn main() {
    //Gathering temp value (f64)
    println!("Please input temperature :)");

    let mut  temp = String::new();
    io::stdin()
        .read_line(&mut temp)
        .expect("Failed to read data");
    
    //Converting temp to a 64-bit float
    let temp = temp.trim();
    let temp:f64= temp.parse().expect("Please provide a float value!");
    //Gathering type of temp (Celcius, Fahrenheit, Kelvin?)

    println!("Please input type of temperature as c for Celcius, f for Fahrenheit, k for Kelvin");

    let mut temptype= String::new();
    io::stdin()
        .read_line(&mut temptype)
        .expect("Failed to read data");
    let temptype = temptype.trim();
    if temptype == "c" || temptype == "f" || temptype == "k" {
        println!("You Chose {temptype}");
    } else {
        println!("Please enter c, f or k");
        return;
    }
    let temptype:char = temptype.parse().expect("Please provide a character value!");
    //We now have a temperature value in f64, and a temperature type in char. 


    //Conversion of the temperature to the types, and printing.
    let celcius: f64 = tocelcius(temp, temptype);
    let fahrenheit: f64 = tofahrenheit(temp, temptype);
    let kelvin: f64 = tokelvin(temp, temptype);
    println!("Your results are:");
    println!("Kelvin: {kelvin:.5}\nCelcius: {celcius:.5}\nFahrenheit: {fahrenheit:.5}");
}

//Converting to Celcius

fn tocelcius(temperature: f64, temperaturetype: char) -> f64 {
    //Values inside the function : temperature = f64, temperaturetype = char
    //Values to return, temperature
    if temperaturetype == 'c' {
        temperature
    } 
    else if temperaturetype == 'f' {
        (temperature - 32.0) * 5.0/9.0
    } else {
        temperature - 273.15
    }
}

//Converting to Fahrenheit

fn tofahrenheit(temperature: f64, temperaturetype: char) -> f64 {
    //Values inside the function : temperature = f64, temperaturetype = char
    //Values to return, temperature
    if temperaturetype == 'f' {
        temperature
    } 
    else if temperaturetype == 'c' {
        temperature * 9.0/5.0 + 32.0
    } else {
        (temperature - 273.15) * 9.0/5.0 + 32.0
    }
}

//Converting to Kelvin

fn tokelvin(temperature: f64, temperaturetype: char) -> f64 {
    //Values inside the function : temperature = f64, temperaturetype = char
    //Values to return, temperature
    if temperaturetype == 'k' {
        temperature
    } 
    else if temperaturetype == 'f' {
        (temperature - 32.0) * 5.0/9.0 + 273.15 
    } else {
        temperature + 273.15 
    }
}