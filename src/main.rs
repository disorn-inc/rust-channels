use std::{sync::{Arc, mpsc}, thread};

fn main() {
    let loots = vec![10, 20, 30];
    let mut crabby_gold_coins = 100;
    
    // publisher and receiver
    let (sender, receiver) = mpsc::sync_channel::<i32>(loots.len());
    let sender_arc = std::sync::Arc::new(sender);
    
    for loot in loots.clone().into_iter() {
        thread::spawn({
            let sender = Arc::clone(&sender_arc);
            move || {
                sender.send(loot).unwrap();
            }
        });
    }
    
    for _ in 0..loots.len() {
        let received_loot = receiver.recv().unwrap();
        crabby_gold_coins += received_loot;
    }
    
    println!("Crabby's gold coins: {}", crabby_gold_coins);
}
