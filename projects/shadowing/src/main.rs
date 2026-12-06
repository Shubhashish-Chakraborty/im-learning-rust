fn main() {
    let x = 5; // this was a different variable
    let x = x + 1; // this is also a different variable BUT with same name got it. hence, 2nd variable overshadows the 1st.
    {
        let x = x * 2;
        println!("Value of x is (from inner scope) = {x}"); // 12
    }
    // When that scope is over, the inner shadowing ends and x returns to being 6
    println!("Value of x is = {x}");

    //another good example for shadowing:
    // say our program asks a user to show how many spaces they want between some text by inputting space characters, and then we want to store that input as a number:

    let spaces = "       ";
    let spaces = spaces.len();
    println!("This much amount of spaces is what the user wants: {spaces}");

    // with shadowing we can change the data type and at the same time use the same variable name.
    // with mut this would have given a compile time error.
    // The first spaces variable is a string type, and the second spaces variable is a number type.
}