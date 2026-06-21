use std::collections::HashMap;

pub fn main() {
    let mut maps = HashMap::new();
    // HashMap::new() 新建
    maps.insert("Blue".to_string(), 10);
    maps.insert("Yellow".to_string(), 50);

    // 使用 迭代生成 Map
    let vec = vec![("Blue1".to_string(), 10), ("Yellow1".to_string(), 50)];
    let _maps1: HashMap<_, _> = vec.into_iter().collect();

    // 查找
    let search_key = "Blue".to_string();
    let _value = maps.get(&search_key).copied().unwrap_or(0);

    // 遍历
    for (key, val) in &maps {
        println!("K:{key} V:{val}");
    }

    // 更新 Map

    let mut maps = HashMap::new();
    maps.insert("Blue".to_string(), 10);
    //1. 替换
    maps.insert("Blue".to_string(), 25); // 在此时会将前面的那一个替换掉

    //2. 如果存在就不替换
    maps.entry("Blue".to_string()).or_insert(25);

    //3. 基于原有Key对应的值进行更新
    let text = "hello world wonderful world";
    let mut maps = HashMap::new();
    for word in text.split_whitespace() {
        let count = maps.entry(word).or_insert(1);
        *count += 1;
    }
    println!("{maps:#?}");
}
