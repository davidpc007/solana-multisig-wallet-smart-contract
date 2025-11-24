import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Connection, PublicKey, sendAndConfirmTransaction, Transaction, SystemProgram } from "@solana/web3.js";
import { SolanaMultiSigWallet } from "../target/types/solana_multi_sig_wallet";
import { expect } from "chai";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";

let cluster = "devnet";

const connection =
  cluster == "localnet"
    ? new Connection("http://localhost:8899", "confirmed")
    : new Connection("https://api.devnet.solana.com", "confirmed");

anchor.setProvider(anchor.AnchorProvider.env());

const program = anchor.workspace.solanaMultiSigWallet as Program<SolanaMultiSigWallet>;

const owner = anchor.web3.Keypair.fromSecretKey(
  bs58.decode(
    "52YxqpfmtKraWwMucXvjvFRHaXE1jYMarnPC34kWJs1Ltxy1KwK2Bdrum1EBTuuC8YKazbiLg3F3HUEgQSVd1Q5v"
  )
);

const signer1 = anchor.web3.Keypair.fromSecretKey(
  new Uint8Array([
    77, 98, 110, 254, 172, 122, 195, 178, 69, 20, 253, 21, 27, 121, 111, 44,
    33, 180, 116, 153, 99, 208, 8, 203, 57, 147, 18, 217, 22, 112, 18, 9, 12,
    236, 235, 92, 123, 243, 106, 15, 32, 172, 247, 166, 40, 234, 116, 158,
    152, 195, 98, 73, 87, 115, 94, 107, 242, 36, 19, 12, 66, 248, 230, 251,
  ])
);

const signer2 = anchor.web3.Keypair.fromSecretKey(
  new Uint8Array([
    246, 178, 186, 25, 177, 17, 149, 237, 92, 11, 167, 16, 64, 244, 18, 204,
    160, 162, 164, 145, 146, 101, 143, 192, 167, 212, 25, 115, 34, 75, 112,
    42, 64, 216, 229, 178, 27, 23, 122, 153, 53, 64, 221, 63, 160, 125, 128,
    202, 102, 234, 103, 129, 208, 247, 237, 108, 80, 240, 39, 251, 251, 190,
    254, 40,
  ])
);

const signer3 = anchor.web3.Keypair.fromSecretKey(
  new Uint8Array([62, 117, 92, 235, 232, 227, 233, 27, 235, 78, 42, 79, 242, 114, 145, 77, 196, 144, 2, 251, 204, 40, 66, 94, 240, 168, 159, 73, 117, 19, 153, 54, 138, 221, 238, 221, 222, 232, 170, 229, 71, 86, 2, 239, 126, 192, 233, 192, 62, 142, 75, 203, 102, 217, 21, 166, 205, 194, 220, 223, 12, 86, 214, 3])
);

console.log("🚀 ~ owner:", owner.publicKey.toBase58());
console.log("🚀 ~ signer1:", signer1.publicKey.toBase58());
console.log("🚀 ~ signer2:", signer2.publicKey.toBase58());
console.log("🚀 ~ signer3:", signer3.publicKey.toBase58());

let recipient = new PublicKey("GEJLf2p7xrrnj8UHEBTJTBzMyLrU5ULoEfR5eo8JEHAQ");
let multisigPda: PublicKey;

describe("solana-multi-sig-wallet", () => {

  before(async () => {
    [multisigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("multisig"), owner.publicKey.toBuffer()],
      program.programId
    );

    console.log("🚀 ~ multisigPda:", multisigPda);
  });

  it("Initializes a multi-sig wallet", async () => {
    const threshold = 2;
    const signers = [signer1.publicKey, signer2.publicKey, signer3.publicKey];

    try {
      const tx = new Transaction;

      const ix = await program.methods
        .initialize(threshold, signers)
        .accounts({
          owner: owner.publicKey,
        })
        .instruction();

      tx.add(ix);
      tx.feePayer = owner.publicKey;
      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
      tx.sign(owner);

      console.log(await connection.simulateTransaction(tx));

      const signature = await sendAndConfirmTransaction(connection, tx, [owner]);
      console.log(
        "✅ Initialize transaction signature:",
        `https://solscan.io/tx/${signature}?cluster=devnet`
      );

    } catch (err) {
      console.error("Error initializing multisig:", err);
      throw err;
    }
  });

  it("Creates a transaction proposal", async () => {

    const transferIx = SystemProgram.transfer({
      fromPubkey: multisigPda,    // PDA signer
      toPubkey: recipient,
      lamports: 1_000_000,        // any amount you want
    });
    
    const instruction = {
      programId: transferIx.programId,
      accounts: transferIx.keys.map(k => ({
        pubkey: k.pubkey,
        isSigner: k.isSigner,
        isWritable: k.isWritable,
      })),
      data: Buffer.from(transferIx.data), 
    };

    const description = "Test transfer transaction";


    const tx = new Transaction;

    const ix = await program.methods
      .createTransaction([instruction], description)
      .accounts({
        multisig: multisigPda,
        proposer: signer1.publicKey,
      })
      .instruction();

    tx.add(ix);
    tx.feePayer = signer1.publicKey;
    tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
    tx.sign(signer1);

    console.log(await connection.simulateTransaction(tx));

    const signature = await sendAndConfirmTransaction(connection, tx, [signer1]);
    console.log(
      "✅ Create transaction proposal signature:",
      `https://solscan.io/tx/${signature}?cluster=devnet`
    );

  });

  it("Approves a transaction", async () => {
    // Fetch the multisig account to get the current transaction count
    const multisigAccount = await program.account.multisig.fetch(multisigPda);
    // The transaction ID is transaction_count - 1 (because count is incremented after creation)
    const transactionId = multisigAccount.transactionCount.toNumber() - 1;
    
    // Convert transaction ID to little-endian bytes (8 bytes for u64)
    const transactionIdBytes = Buffer.allocUnsafe(8);
    transactionIdBytes.writeBigUInt64LE(BigInt(transactionId), 0);
    
    const [transactionPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("transaction"),
        multisigPda.toBuffer(),
        transactionIdBytes,
      ],
      program.programId
    );

    const tx = new Transaction;

    const ix = await program.methods
      .approveTransaction()
      .accounts({
        transaction: transactionPda,
        multisig: multisigPda,
        approver: signer2.publicKey,
      })
      .instruction();

    tx.add(ix);
    tx.feePayer = signer2.publicKey;
    tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
    tx.sign(signer2);

    console.log(await connection.simulateTransaction(tx));

    const signature = await sendAndConfirmTransaction(connection, tx, [signer2]);
    console.log(
      "✅ Create transaction proposal signature:",
      `https://solscan.io/tx/${signature}?cluster=devnet`
    );
  });

  it("Executes a transaction when threshold is met", async () => {
    // Fetch the multisig account to get the current transaction count
    const multisigAccount = await program.account.multisig.fetch(multisigPda);
    // The transaction ID is transaction_count - 1 (because count is incremented after creation)
    const transactionId = multisigAccount.transactionCount.toNumber() - 1;
    
    // Convert transaction ID to little-endian bytes (8 bytes for u64)
    const transactionIdBytes = Buffer.allocUnsafe(8);
    transactionIdBytes.writeBigUInt64LE(BigInt(transactionId), 0);
    
    const [transactionPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("transaction"),
        multisigPda.toBuffer(),
        transactionIdBytes,
      ],
      program.programId
    );

    const tx = new Transaction;

    const ix = await program.methods
      .executeTransaction()
      .accounts({
        transaction: transactionPda,
        multisig: multisigPda,
        executor: signer3.publicKey,
      })
      .remainingAccounts([
        { pubkey: multisigPda, isWritable: true, isSigner: false },
        { pubkey: recipient, isWritable: true, isSigner: false },
        { pubkey: SystemProgram.programId, isWritable: false, isSigner: false }
      ])
      .instruction();

    tx.add(ix);
    tx.feePayer = signer3.publicKey;
    tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash;
    tx.sign(signer3);

    console.log(await connection.simulateTransaction(tx));

    const signature = await sendAndConfirmTransaction(connection, tx, [signer3]);
    console.log(
      "✅ Execute transaction signature:",
      `https://solscan.io/tx/${signature}?cluster=devnet`
    );
  });

  // it("Adds a new signer", async () => {
  //   const newSigner = Keypair.generate();

  //   try {
  //     const tx = await program.methods
  //       .addSigner(newSigner.publicKey)
  //       .accounts({
  //         authority: owner.publicKey,
  //       })
  //       .signers([owner])
  //       .rpc();

  //     console.log("Add signer transaction signature:", tx);

  //     // Verify signer was added
  //     const multisigAccount = await program.account.multisig.fetch(multisigPda);
  //     expect(multisigAccount.signers.length).to.equal(4);
  //     expect(multisigAccount.signers.some(s => s.toString() === newSigner.publicKey.toString())).to.be.true;
  //   } catch (err) {
  //     console.error("Error adding signer:", err);
  //     throw err;
  //   }
  // });

  // it("Removes a signer", async () => {
  //   const signerToRemove = signer3.publicKey;

  //   try {
  //     const tx = await program.methods
  //       .removeSigner(signerToRemove)
  //       .accounts({
  //         authority: owner.publicKey,
  //       })
  //       .signers([owner])
  //       .rpc();

  //     console.log("Remove signer transaction signature:", tx);

  //     // Verify signer was removed
  //     const multisigAccount = await program.account.multisig.fetch(multisigPda);
  //     expect(multisigAccount.signers.length).to.equal(3);
  //     expect(multisigAccount.signers.some(s => s.toString() === signerToRemove.toString())).to.be.false;
  //   } catch (err) {
  //     console.error("Error removing signer:", err);
  //     throw err;
  //   }
  // });

  // it("Updates the threshold", async () => {
  //   const newThreshold = 3;

  //   try {
  //     const tx = await program.methods
  //       .updateThreshold(newThreshold)
  //       .accounts({
  //         authority: owner.publicKey,
  //       })
  //       .signers([owner])
  //       .rpc();

  //     console.log("Update threshold transaction signature:", tx);

  //     // Verify threshold was updated
  //     const multisigAccount = await program.account.multisig.fetch(multisigPda);
  //     expect(multisigAccount.threshold).to.equal(newThreshold);
  //   } catch (err) {
  //     console.error("Error updating threshold:", err);
  //     throw err;
  //   }
  // });

});
