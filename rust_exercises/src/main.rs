use std::io;
fn main() {
//    println!("{}", append_string(&mut String::from("Hello  ")));
    // let string1="hello world";
    // let string2 ="rust is fun";
    // println!("{}", first_word(s));  
    // println!("{}", longest(string1,string2))
    let balance = 100;

    let tx = Transactions {
        kind: TransactionsType::Transfer,
        amount: 10,
    };
    println!("{:?}", apply(balance, &tx));

    let balance = 100;

    let tx = Transactions {
        kind: TransactionsType::Mint,
        amount: 10,
    };
    println!("{:?}", apply(balance, &tx));

     let balance = 100;

    let tx = Transactions {
        kind: TransactionsType::Burn,
        amount: 10,
    };
    println!("{:?}", apply(balance, &tx));

}
// 1 Ownership basics
// Write a function that takes a String, appends text, and returns it. Then try passing the same String twice. Fix with borrowing.
// Focus: moves vs references, clone, &mut.
fn append_string(text :&mut String)->String{
   println!("Enter a String! ");
   let mut str=String::new();
   io::stdin().read_line(&mut str).expect("entered something un-usual");
    text.push_str(&str);

    return text.to_string();
    
}

// 2 .Borrowing and slices
// Implement fn first_word(s: &str) -> &str that returns the first word without allocating.
// Focus: string slices, borrowing rules.
// Lifetimes (the “longest” function)
fn first_word(s: &str) -> &str {
    let bytes=s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    &s[..]  // if no space is found, return the entire string
}

// 3. Lifetimes (the “longest” function)
// Implement fn longest<'a>(x: &'a str, y: &'a str) -> &'a str.
// Add a struct holding a &str with an explicit lifetime.
// Focus: lifetime annotations, return-by-reference.

fn longest<'a>(x:&'a str, y:&'a str)->&'a str {
    if x.len() > y.len() {
        x
    }
    else{
        y
    }
}

// 4 . Enums and pattern matching
// Define a Transaction enum (Transfer, Mint, Burn) with data. Write fn apply(balance: u128, tx: &Transaction) -> Result<u128, String>.
// Focus: enums, exhaustive matches, error handling.

enum TransactionsType {
    Transfer,
    Mint,
    Burn,
}
struct Transactions { 
    kind : TransactionsType,
    amount : u128,
}
fn apply(balance: u128 , tx : &Transactions)->Result<u128,String>{
match tx.kind {
    TransactionsType::Transfer => {
        if balance < tx.amount {
            Err("Insufficient balance".to_string())
        } else {
            Ok(balance - tx.amount)
        }
    }
    TransactionsType::Mint => Ok(balance + tx.amount),
    TransactionsType::Burn => Ok(balance - tx.amount),
}
}

// 5 . Traits and generics
// Define a trait Payable { fn pay(&mut self, amount: u128) -> bool }. Implement for two types with different rules. Write a generic fn settle<T: Payable>(t: &mut T, amt: u128) -> bool.
// Focus: trait bounds, generics, method receivers.

