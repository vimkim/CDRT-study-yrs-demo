use std::env;
use std::fs;

use yrs::{
    Doc,
    GetString,      // for text.get_string(&txn)
    ReadTxn,
    StateVector,
    Text,           // for text.insert(&mut txn, ...)
    Transact,
    Update,
};
use yrs::updates::decoder::Decode; // for Update::decode_v1

fn main() -> anyhow::Result<()> {
    let mode = env::args().nth(1).unwrap_or_else(|| "write".to_string());

    match mode.as_str() {
        "write" => write_initial_state()?,
        "read" => read_final_state()?,
        other => {
            eprintln!("Unknown mode: {other}. Use 'write' or 'read'.");
        }
    }

    Ok(())
}

fn write_initial_state() -> anyhow::Result<()> {
    // Create a Y document and insert text
    let doc = Doc::new();
    let text = doc.get_or_insert_text("editor");

    {
        let mut txn = doc.transact_mut();
        text.insert(&mut txn, 0, "Hello from Rust");
        println!("Rust(write): initial text = {:?}", text.get_string(&txn));
    } // mutable txn dropped here

    // Encode full state as a v1 update using a read transaction
    let update = doc
        .transact()
        .encode_state_as_update_v1(&StateVector::default());
    fs::write("../state_from_rust.bin", update)?;
    println!("Rust(write): wrote ../state_from_rust.bin");

    Ok(())
}

fn read_final_state() -> anyhow::Result<()> {
    // Read update produced by Bun/Yjs
    let bytes = fs::read("../state_from_bun.bin")?;
    println!(
        "Rust(read): read {} bytes from ../state_from_bun.bin",
        bytes.len()
    );

    let doc = Doc::new();

    // 1) apply update in a mutable transaction
    {
        let mut txn = doc.transact_mut();
        let update = Update::decode_v1(&bytes)?;
        txn.apply_update(update);
    } // mutable txn dropped here

    // 2) get the text type (this can create it if missing)
    let text = doc.get_or_insert_text("editor");

    // 3) read it in a read transaction
    let txn = doc.transact();
    println!("Rust(read): final text = {:?}", text.get_string(&txn));

    Ok(())
}

