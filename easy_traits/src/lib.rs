#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) -> &mut Self;

    fn append_number(&mut self, nb_to_append: f64) -> &mut Self;

    fn remove_punctuation_marks(&mut self) -> &mut Self;
}

impl AppendStr for StringValue {
    fn append_str(&mut self, str_to_append: String) ->  &mut Self {
        self.value += &str_to_append;
        self
    }

    fn append_number(&mut self, nb_to_append: f64) -> &mut Self{
        self.append_str(nb_to_append.to_string())
    }

    fn remove_punctuation_marks(&mut self) -> &mut Self{
        self.value = self.value.replace(['.', ',', '?', '!'], "");
        self
    }
}