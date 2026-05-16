use axum::{routing::{post, get}, Router,};
use serde::{Serialize, Deserialize};
use serde_json::{Value, json};
use std::fs;

#[derive(Deserialize, Serialize)]
struct Chats{
    msg: String,
}

#[tokio::main]
async fn main(){
    let app = Router::new()
        .route("/upload", post(got_it))
        .route("/get", get(send));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn got_it(msg: String){
    let text = fs::read_to_string("chats.json").unwrap();

    let mut data: Value = serde_json::from_str(&text).unwrap();

    data.as_array_mut().unwrap().push(json![msg]);
    
    let updated = serde_json::to_string_pretty(&data).unwrap();

    fs::write("chats.json", updated).unwrap();

    println!("{}", msg);
}

async fn send() -> String{
    println!("idk");
    let text = fs::read_to_string("chats.json").unwrap();
    text
}
