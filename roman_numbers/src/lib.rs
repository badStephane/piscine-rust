#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(mut num: u32) -> Self {
        let mut roman_num = Vec::new();
        let values = [1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
        let digits = [
            (vec![RomanDigit::M], 1),
            (vec![RomanDigit::C, RomanDigit::M], 1),
            (vec![RomanDigit::D], 1),
            (vec![RomanDigit::C, RomanDigit::D], 1),
            (vec![RomanDigit::C], 1),
            (vec![RomanDigit::X, RomanDigit::C], 1),
            (vec![RomanDigit::L], 1),
            (vec![RomanDigit::X, RomanDigit::L], 1),
            (vec![RomanDigit::X], 1),
            (vec![RomanDigit::I, RomanDigit::X], 1),
            (vec![RomanDigit::V], 1),
            (vec![RomanDigit::I, RomanDigit::V], 1),
            (vec![RomanDigit::I], 1),
        ];

        for i in 0..values.len() {
            while num >= values[i] {
                for digit in digits[i].0.clone() {
                    roman_num.push(digit);
                }
                num -= values[i];
            }
        }

        if roman_num.is_empty() {
            roman_num.push(RomanDigit::Nulla);
        }

        RomanNumber(roman_num)
    }
}