use num2words::Lang;
use num2words::Num2Words;

pub fn spell(n: u64) -> String {
    let mut str = Num2Words::new(n).lang(Lang::English).to_words().unwrap();
    str = str.replace(" and ", " ");
    format!("{}", str)
}
