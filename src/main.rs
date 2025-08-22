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
#[derive(Debug)] //custom derive proc macro
struct user{
    name:String,
    age:u32,
}

fn main(){
println!() //declarative macro
}
#[post("/user")] //attribute like  procedural macro
fn create_user(){
 sqlx::query("Insert new user ()") //function like pro macro
}