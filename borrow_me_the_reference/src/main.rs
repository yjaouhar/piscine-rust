use borrow_me_the_reference::*;

fn main() {
    let mut a = "bpp--o+er+++sskroi-++lcw".to_owned(); // erroi-w
    let mut b = [
        "5-2".to_owned(),
        "3+2".to_owned(),
        "10-3".to_owned(),
        "5+5".to_owned(),
    ];

    delete_and_backspace(&mut a);
    do_operations(&mut b);

    println!("{:?}", (a,b));

}
