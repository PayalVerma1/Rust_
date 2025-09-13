// struct Square{
//     height:u32,
//     width:u32,
// }
// struct Rectangle{
//     height:u32,
//     width:u32,
// }
// //traits are like interfaces in other languages
// trait Shape{
//     fn area(&self)->u32;
//     fn perimeter(&self)->u32;
// }

// impl Shape for Square{
//     fn area(&self)->u32{
//         return self.height *self.width
//     }
//     fn perimeter(&self)->u32{
//        return (self.height)*4
//     }
//     // fn shape()->String{
//     //     return String::from("Square");
//     // }
// }
// impl Shape for Rectangle{
//     fn area(&self)->u32{
//        return  self.height *self.width
//     }
//     fn perimeter(&self)->u32 {
//        return 2 * (self.height + self.width)
//     }
//     // fn shape()->String{
//     //     return String::from("Rectangle");
//     // }
// }
// fn main() {
//     let sq = Square{height: 5, width: 5};
//     let rect = Rectangle{height: 5, width: 10};
//     let (area,perimeter):(u32,u32)= get_area_and_perimeter(rect);
//     println!("The area of the square is {}", sq.area());
//     // println!("The area of the rectangle is {}", rect.area());
//    println!("Area: {}, Perimeter: {}", area, perimeter);

//     // println!("The shape of the square is {}", Square::shape());
// }
// fn get_area_and_perimeter(s:impl Shape)->(u32,u32){
//     return (s.area(),s.perimeter())
// }
//{:?} calls debug trait and call fmt function
//{} calls display trait and call fmt function
// #[derive(Debug)]
// //custom traits - Debug : given a trait derive that trait by default for developers
// // Display -does not derive the trait by default - for end users 
// struct User{
//     name:String,
//     age:u32,
// }
// fn main(){
//     let u =User{
//         name:String::from("Payal"),
//         age:21,
//     };
//  println!("{:?}",u);
// }
//#[derive(Debug)] //custom derive proc macro
// struct user{
//     name:String,
//     age:u32,
// }

// fn main(){
// println!() //declarative macro
// }
// #[post("/user")] //attribute like  procedural macro
// fn create_user(){
//  sqlx::query("Insert new user ()") //function like pro macro
// }

// use std::convert::TryInto;

// // Define errors
// #[derive(Debug)]
// pub struct DeserializeError; // Simple custom error

// trait Serialise {
//     fn serialise(&self) -> Vec<u8>;
// }

// trait Deserialise {
//     fn deserialise(v: &[u8]) -> Result<Swap, DeserializeError>;
// }

// struct Swap {
//     qt_1: u32,
//     qt_2: u32,
// }

// impl Serialise for Swap {
//     fn serialise(&self) -> Vec<u8> {
//         let mut v = vec![];
//         v.extend_from_slice(&self.qt_1.to_be_bytes());
//         v.extend_from_slice(&self.qt_2.to_be_bytes());
//         v
//     }
// }

// impl Deserialise for Swap {
//     fn deserialise(v: &[u8]) -> Result<Swap, DeserializeError> {
//         if v.len() < 8 {
//             return Err(DeserializeError);
//         }

//         // convert slices to arrays
//         let qt_1 = u32::from_be_bytes(
//             v[0..4].try_into().map_err(|_| DeserializeError)?
//         );
//         let qt_2 = u32::from_be_bytes(
//             v[4..8].try_into().map_err(|_| DeserializeError)?
//         );
//         Ok(Swap { qt_1, qt_2 })
//     }
// }
// fn main() {
//     let s = Swap { qt_1: 10, qt_2: 20 };
//     let bytes = s.serialise();
//     println!("{:?}", bytes); // [0, 0, 0, 10, 0, 0, 0, 20]
//     let swap2 = Swap::deserialise(&bytes).unwrap();
//     println!("qt_1: {}, qt_2: {}", swap2.qt_1, swap2.qt_2); // 10, 20
// }
// use solana_sdk::signer::{keypair::Keypair,Signer};
//  fn main(){
// let keypair=Keypair::new();
// println!("{}",keypair.pubkey());
// println!("{:?}",keypair.to_bytes());
// }
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
async fn main()->Result<()>{
    let program_address = Pubkey::from_str("11111111111111111111111111111111")?;
    let seeds = &[b"my seed"];
    let (pda, bump) = Pubkey::find_program_address(seeds, &program_address);
    println!("PDA: {}", pda);
    println!("Bump: {}", bump);
    Ok(())
}