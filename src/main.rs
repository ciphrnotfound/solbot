use futures_util::StreamExt;
use reqwest::Url;
use tokio_tungstenite::{ connect_async, tungstenite::protocol::Message};
const SOLANA_WSS_URL: &str = "wss://api.mainnet-beta.solana.com/";

#[tokio::main]
async fn main() {
    println!("Connecting to {}", SOLANA_WSS_URL);
    let url = Url::parse(SOLANA_WSS_URL).expect("Failed to connect");

    let (ws_stream, response ) = connect_async(url).await.expect("Failed to connect to WebSocket");
    
    println!("Connected successfully HTTP Status : {}",response.status() );

    let (_write, mut read) = ws_stream.split();
    while let Some(msg) = read.next().await {
        match msg {
            Ok(Message::Text(text)) => println!("Received Text : {}", text),
            Ok(Message::Binary(bin)) => println!("Received Binary : {}", bin.len()),
            Ok(Message::Close(close)) => println!("Received Close : {}", close),
            Ok(Message::Ping(ping)) => println!("Received Ping : {}", ping),
            Ok(Message::Pong(pong)) => println!("Received Pong : {}", pong),
            Ok(Message::Frame(frame)) => println!("Received Frame : {}", frame),
            Ok(Message::Close(_)) => { 
                println!("Connection Closed by server");
                break;
            }
            Err(e) =>  { 
                println!("Error : {}", e);
                break;
            }
            _=> println!("Received unknown message type"),
            
        }
    }   
 }
