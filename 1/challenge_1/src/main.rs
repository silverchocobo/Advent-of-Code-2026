 use std::fs;
 use std::collections::HashMap;

fn main() {
   most_called();
   least_called();
}

fn most_called() {
   let contents = fs::read_to_string("src/main.rs")
        .expect("should read the file lol");

   let mut unique_ids:HashMap<&str, u32> = HashMap::new();

   let mut multiplication:u64 = 1;

   let lines = contents.lines();

   for line in lines {
      if !unique_ids.contains_key(line) {
         unique_ids.insert(line, 1);
      }
      else {
         *unique_ids.entry(line).or_insert(0) += 1;
      }
   };

   let mut most_called: Vec<HashMap<&str, u32>> = Vec::with_capacity(3);

   most_called.push(HashMap::new());
   most_called[0].insert("",0);
   most_called.push(HashMap::new());
   most_called[1].insert("",0);
   most_called.push(HashMap::new());
   most_called[2].insert("",0);

   for (key, value) in &unique_ids {

      if let Some(&first) = most_called[0].values().next() && 
      let Some(&second) = most_called[1].values().next() &&
      let Some(&third) = most_called[2].values().next()
        {
         if *value > first {
            println!("aaa");
            most_called[1] = most_called[0].clone();
            most_called[0].clear();
            most_called[0].insert(*key, *value);
            continue;
         }
         if *value > second {
            most_called[2] = most_called[1].clone();
            most_called[1].clear();
            most_called[1].insert(*key, *value);
            continue;
         }
      
         if *value > third {
            most_called[2].clear();
            most_called[2].insert(*key, *value);
         }
      }
   }
   for maps in most_called {
      for (key, value) in &maps {
         println!("{}: {}", key, value);
         multiplication *= key.parse::<u64>().expect("not a number");
      }
   }
   println!("Multiplication {}", multiplication)
}

fn least_called() {
    let contents = fs::read_to_string("src/main.rs")
        .expect("should read the file lol");

   let mut unique_ids:HashMap<&str, u32> = HashMap::new();

   let mut multiplication:u64 = 1;

   let lines = contents.lines();

   for line in lines {
      if !unique_ids.contains_key(line) {
         unique_ids.insert(line, 1);
      }
      else {
         *unique_ids.entry(line).or_insert(0) += 1;
      }
   };

   let mut least_called: Vec<HashMap<&str, u32>> = Vec::with_capacity(3);

   least_called.push(HashMap::new());
   least_called[0].insert("",1000);
   least_called.push(HashMap::new());
   least_called[1].insert("",1000);
   least_called.push(HashMap::new());
   least_called[2].insert("",1000);

   for (key, value) in &unique_ids {

      if let Some(&first) = least_called[0].values().next() && 
      let Some(&second) = least_called[1].values().next() &&
      let Some(&third) = least_called[2].values().next()
        {
         if *value < first {
            println!("aaa");
            least_called[1] = least_called[0].clone();
            least_called[0].clear();
            least_called[0].insert(*key, *value);
            continue;
         }
         if *value < second {
            least_called[2] = least_called[1].clone();
            least_called[1].clear();
            least_called[1].insert(*key, *value);
            continue;
         }
      
         if *value < third {
            least_called[2].clear();
            least_called[2].insert(*key, *value);
         }
      }
   }
   for maps in least_called {
      for (key, value) in &maps {
         println!("{}: {}", key, value);
         multiplication *= key.parse::<u64>().expect("not a number");
      }
   }
   println!("Multiplication {}", multiplication)

   
}