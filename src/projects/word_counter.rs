use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;


pub fn word() {
    let block_text = String::from("introduced by G.E. Moore. Think of the sentence “It is raining outside, but I don’t think that it is raining outside” That seems contradictory, 
        but it might not be the case. lets take the sentence “It is raining outside, but Kervyne does not believe so.” The above sentence is not contradictory, and thus the first sentence 
        is not either. “It is raining outside, but X does not believe so.” this would not be contradictory no matter what you replace X with. (of course, it could be wrong, perhaps X does believe so) 
        “p but I don’t believe that p”, “p but I believe that not-p” These are Moore-paradoxical sentences. Why do they seem contradictory, when they are not? Here is Moore’s answer: “Whereof one does not know, 
        one should not speak.” Basically, when you say that “I think that p” you imply that you believe that p. If you don’t know it, you shouldn’t be saying it. 
        Its like telling someone “Have you stopped raping people?” That is a bold claim, and by saying so you’re clearly implying that you believe that the subject raped people in the past. 
        thus, “It is raining” asserts that you know it is raining, while “but I don’t think that it is raining” asserts that you don’t know its raining, both half of the sentences contradict each other, 
        and are thus paradoxical. now, what if you just think that it is probably raining? In that case you shouldn’t be saying “It is raining” in the first place, you should be saying that “Its probably raining, 
        but I don’t think it is.” in this case, you would only be saying that I know it is probably the case that P, but I don’t believe that P. That is perfectly fine.
        Thus, all sentences are implied knowledge claims. Tags: [[Epistemology]] References: [[Understanding knowledge M. Huemer]] ");

    //Entry uses the string inside the word variable as an ID. 
    //It checks if the string's u32 counterpart is occupied or vacant, these are return types.
    //If it returns vacant, then it returns a type to .or_insert. 
    //then see's the type of .entry() is vacant, then it creates a &mut for u32,
    //adds a value to u32: 0 inside the hashmap then returns the &mut back to variable count.
    //Otherwise if the type is occupied then it returns the &mut already inside the hashmap back to variable count.
    //++1
    
    //for word in block_text.split_whitespace() {                                       
    //    let count = word_count.entry(word.to_string()).or_insert(0);  
    //    *count += 1;
    //}

    //Splits the text into individual words.
    let words: Vec<String> = block_text.split_whitespace().map(|w| w.to_string()).collect();    
    let num_threads = 3;
    let chunk_size = (words.len() + num_threads - 1) / num_threads;
    //Turns the chunks (strings inside the words: vec) into their own owned vecs.
    //.chunks() returns a reference of each string slices.
    //.map() then converts those references into actual owned vecs.
    let chunks: Vec<Vec<String>> = words.chunks(chunk_size).map(|c| c.to_vec()).collect();

    //Store all the spawned threads into a vec.
    //let mut handles = vec![];
    //For loop to spawn a new thread for each chunk then store a handle for each thread into a vec.
    //for chunk in chunks {
    //    let handle = std::thread::spawn(move || count_words(chunk));
    //    handles.push(handle);
    //}

    //New mutable hashmap for collecting all the words from all chunks
    //let mut final_counts: HashMap<String, u32> = HashMap::new();
    //.join() method returns a Ok(value) when a child thread ends successfully, otherwise it returns a Err(Box<dyn Any + Send>).
    //We iterate for both word/count value in every chunk within the return result.
    //Then we look into the chunk, if it exists add the value of the count into the hashmap, otherwise default to 0.
    //Dereference to actually change the data globally.

    //for handle in handles{
    //    match handle.join() {
    //        Ok(result) => {
    //            for (word, count) in result {
    //                *final_counts.entry(word).or_insert(0) += count; 
    //            }
    //        }
    //        Err(e) => println!("panicked {:?}", e),
    //    }
    //}

    //wrap the hashmap into Arc so that we can have a pointer across different threads.
    //Mutex so that we can mutate it. Only allows one thread to mutate the data inside the Arc pointer.
    let shared_counts: Arc<Mutex<HashMap<String, u32>>> = Arc::new(Mutex::new(HashMap::new()));
    let mut handles = Vec::new();

    for chunk in chunks {
        //Clone the pointer so that every thread has it.
        let shared_counts = Arc::clone(&shared_counts);
        //Spawn new threads for each chunk.
        let handle = thread::spawn(move || {
            for word in chunk {
                //.lock() Blocks every other thread in handle until the Mutex that thread 1 is using is set free.
                let mut guard = match shared_counts.lock() {
                    //Both cases returns the same type that .lock() returns. 
                    Ok(g) => g,
                    Err(poisoned) => poisoned.into_inner(), 
                };
                //Checks if word has u32, if not insert 0 then add 1. Otherwise, add 1 anyway.
                *guard.entry(word.to_string()).or_insert(0) += 1;
            }
        });
        handles.push(handle);
    }
    //just checks if any thread in the loop panicked.
    for handle in handles {
        if let Err(e) = handle.join() {
            println!("panicked: {:?}", e);
        }
    }

    //This is to just give main() access to the hashmap wrapped in Mutex
    let final_counts = match shared_counts.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };

    //Code here is just boilerplate i copy pasted coz i was too lazy to do it on my own.
    let mut counts_vec: Vec<(String, u32)> = final_counts
        .iter()
        .map(|(word, count)| (word.clone(), *count))
        .collect();

    counts_vec.sort_by(|a, b| b.1.cmp(&a.1));
    for (word, count) in &counts_vec {
        println!("{}: {}", word, count);
    }
}
    
//takes the Vec<String> stored inside the chunks variable as an argument. (The one iterated by the for loop from the Vec<Vec<String>>).
//Declare a new mutable hashmap.
//Iterate for word into the chunk. .entry() returns a type, occupied/unoccupied, .or_insert returns mutable 0 if unccopied. 
//Otherwise add 1 and returns the new value as mutable.
//fn count_words(chunk: Vec<String>) -> HashMap<String, u32> {
//    let mut counts: HashMap<String, u32> = HashMap::new();
//    for word in chunk {
//        *counts.entry(word).or_insert(0) += 1;
//    }
//    counts
//}