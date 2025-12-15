use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

use serde_json::Value;
use uuid::Uuid;

fn main() {
    let pathbuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let active_ids = get_active_user_ids(&pathbuf);
    let objects = filter_active_users(&pathbuf, active_ids);

    let output = File::create("files/output.json").unwrap();
    serde_json::to_writer_pretty(output, &objects).unwrap();

    // Verify num objects
    let path = pathbuf.join("files/output.json");
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let value: Value = serde_json::from_reader(reader).unwrap();
    let num_obj = value.as_array().unwrap().iter().len();
    println!("Number of objects: {}", num_obj);

    // Unique phone numbers
    let mut unique = HashSet::new();
    let mut duplicates = HashMap::new();
    for obj in value.as_array().unwrap() {
        let phone_number = {
            let meta = obj.get("app_metadata").unwrap();
            let phone = meta.get("phone_number").unwrap();
            let v: String = serde_json::from_value(phone.clone()).unwrap();
            v
        };

        if unique.contains(&phone_number) {
            //println!("Duplicate phone number: {}", phone_number);
            match duplicates.get_mut(&phone_number) {
                Some(num) => *num += 1,
                None => {
                    duplicates.insert(phone_number, 1);
                }
            }
            continue;
        }

        unique.insert(phone_number);
    }

    println!("Duplicates");
    for (k, v) in duplicates {
        println!("\t- {} {} times", k, v);
    }
    println!("Unique phone numbers: {}", unique.len());
}

fn filter_active_users(pathbuf: &PathBuf, active_ids: HashSet<Uuid>) -> Vec<Value> {
    let path = pathbuf.join("files/flex_prod.json");
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let value: Value = serde_json::from_reader(reader).unwrap();

    let mut total_prod_users = 0;
    let mut num_skipped_users = 0;
    let mut num_non_id_users = 0;
    let mut objects: Vec<Value> = Vec::new();

    if let Some(array) = value.as_array() {
        for obj in array {
            total_prod_users += 1;
            let Some(user_id) = obj
                .get("user_id")
                .and_then(|id| id.as_str())
                .and_then(|s| s.parse::<Uuid>().ok())
            else {
                num_non_id_users += 1;
                continue;
            };

            if !active_ids.contains(&user_id) {
                num_skipped_users += 1;
                continue;
            }

            objects.push(obj.clone());
        }
    }

    let num_users = objects.len();
    println!(
        r#"
        List from Tore:
            - total users: {}
            - active users: {}
            - skipped users: {}
            - non id users: {}
        "#,
        total_prod_users, num_users, num_skipped_users, num_non_id_users
    );

    objects
}

fn get_active_user_ids(pathbuf: &PathBuf) -> HashSet<Uuid> {
    let path = pathbuf.join("files/flex_active_users.txt");
    let active_users = File::open(path).expect("Failed to open active users");
    let reader = BufReader::new(active_users);

    let mut active_ids: HashSet<Uuid> = HashSet::new();
    let mut num_skipped_users = 0;

    for line in reader.lines() {
        let line = line.unwrap();
        let first_element = line.split_ascii_whitespace().next().unwrap();

        match first_element {
            "duende_id" => continue,
            "NULL"
            // Benjamins user id
            | "8b3d35da-a0be-41f1-a51b-98dee0df0cb9" => {
                num_skipped_users += 1;
                continue;
            }
            _ => {}
        }

        match first_element.parse::<Uuid>() {
            Ok(uuid) => match active_ids.get(&uuid) {
                Some(_) => eprintln!("Duplicate user id: {}", uuid),
                None => {
                    active_ids.insert(uuid);
                }
            },
            Err(_e) => {
                eprintln!("Failed to parse uuid: {}", first_element);
                continue;
            }
        };
    }

    println!(
        r#"
        List from Jarle
            - active users: {}
            - skipped users: {}
        "#,
        active_ids.len(),
        num_skipped_users,
    );

    active_ids
}
