use {
    anchor_lang::{solana_program::instruction::Instruction, InstructionData, ToAccountMetas},
    litesvm::LiteSVM,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_keypair::Keypair,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_hello() {
    let program_id = first::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    
    // Build first to ensure the .so is present.
    // The relative path assumes anchor build is run beforehand.
    let bytes = include_bytes!("../../../target/deploy/first.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    
    let instruction = Instruction::new_with_bytes(
        program_id,
        &first::instruction::Hello {}.data(),
        first::accounts::Hello {}.to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();

    let res = svm.send_transaction(tx).unwrap();
    
    // Print the logs so the user can see them!
    println!("\n--- TRANSACTION LOGS ---");
    for log in res.logs {
        println!("{}", log);
    }
    println!("------------------------\n");
}
