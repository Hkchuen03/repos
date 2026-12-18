use std::collections::HashMap;
use std::io;

fn list_dept(company: &HashMap<String, Vec<String>>, dept: &str) {
    match company.get(dept) {
        Some(names) => {
            let mut sorted = names.clone();
            sorted.sort();
            println!("{} : {}", dept, sorted.join(","));
        },
        None => println!("There is no {}", dept),
    }
}

fn list_all(company: &HashMap<String, Vec<String>>) {
    for (d, n) in company {
        let mut sorted = n.clone();
        sorted.sort();
        println!("{} : {}", d, sorted.join(","));
    }
}

fn main() {
    let mut company: HashMap<String, Vec<String>> = HashMap::new();
    loop {
        println!("Please enter command");
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("read failed");
        let mut words = Vec::new();
        for w in line.split_whitespace() {
            words.push(w);
        }
        if words.len() == 4 && words[0] == "Add" && words[2] == "to" {
            let name = words[1].to_string();
            let dept = words[3].to_string();
            company.entry(dept).or_insert(Vec::new()).push(name);
            println!("Added {} to {}", words[1], words[3]);
        } else if words.len() == 4 && words[0] == "Delete" && words[2] == "in" {
            let name = words[1].to_string();
            let dept = words[3].to_string();
            match company.get_mut(&dept) {
                Some(names) => {
                    if !names.iter().any(|n| n == &name) {
                        println!("{} is not working in {}", words[1], words[3]);
                    } else {
                        names.retain(|n| n != &name);
                        println!("{} deleted", words[1]);
                    }
                },
                None => println!("There is no {}", dept),
            }
        } else if words.len() == 2 && words[0] == "list" {
            if words[1] == "all" {
                list_all(&company);
            } else {
                list_dept(&company, words[1]);
            }
        } else if words.len() == 1 && words[0] == "End" {
            println!("Bye!");
            break;
        } else {
            println!("Unable to read: {}", line.trim());
        }
    }
}
