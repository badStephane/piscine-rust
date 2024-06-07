pub fn spell(n: u64) -> String {
    if n == 0 {
        return String::from("zero");
    }

    let mut result = String::new();

    let ones = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let teens = ["", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    let tens = ["", "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let thousands = ["", "thousand", "million"];

    let mut num = n;
    let mut thousand_index = 0;

    while num > 0 {
        let chunk = (num % 1000) as usize;
        if chunk > 0 {
            let mut chunk_str = String::new();
            
            if chunk >= 100 {
                chunk_str.push_str(ones[chunk / 100]);
                chunk_str.push_str(" hundred");
                if chunk % 100 > 0 {
                    chunk_str.push_str(" ");
                }
            }

            let remainder = chunk % 100;
            if remainder > 0 {
                if remainder < 10 {
                    chunk_str.push_str(ones[remainder]);
                } else if remainder < 20 {
                    if remainder == 10 {
                        chunk_str.push_str(tens[remainder / 10]);
                    } else {
                        chunk_str.push_str(teens[remainder - 10]);
                    }
                } else {
                    chunk_str.push_str(tens[remainder / 10]);
                    let last_digit = remainder % 10;
                    if last_digit > 0 {
                        chunk_str.push_str("-");
                        chunk_str.push_str(ones[last_digit]);
                    }
                }
            }

            if thousand_index > 0 {
                chunk_str.push_str(" ");
                chunk_str.push_str(thousands[thousand_index]);
            }

            if !result.is_empty() {
                chunk_str.push_str(" ");
            }

            result = chunk_str + &result;
        }

        num /= 1000;
        thousand_index += 1;
    }

    result.trim().to_string()
}