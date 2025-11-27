use serde::Deserialize;
use std::sync::Arc; // Import Arc (Atomic Reference Counting)

#[derive(Deserialize, Debug)]
#[allow(dead_code)] // Silence the unused field warnings
struct Todo {
    #[serde(rename = "userId")]
    user_id: u32,
    id: u32,
    title: String,
    completed: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Create a shared HTTP Client
    // We do this ONCE. We don't want to create a new client inside the loop.
    let client = reqwest::Client::new();
    
    // Vector to hold our "Promises" (JoinHandles)
    let mut handles = vec![];

    println!("Starting 5 concurrent fetches...");

    for i in 1..=5 {
        // 2. Clone the client handle
        // This is CHEAP. It just increments a reference counter.
        // We need a unique 'client' to move into each task.
        let client = client.clone();
        
        // 3. Spawn a background task (Green Thread)
        // tokio::spawn takes a future and runs it in the background.
        // 'move' takes ownership of variables used inside (capture by value).
        let handle = tokio::spawn(async move {
            let url = format!("https://jsonplaceholder.typicode.com/todos/{}", i);
            let resp = client.get(&url).send().await;
            
            // Return a Tuple (id, result) so we know which one finished
            match resp {
                Ok(response) => {
                    // Try to parse JSON
                    match response.json::<Todo>().await {
                        Ok(todo) => Ok(todo),
                        Err(e) => Err(format!("JSON Error: {}", e)),
                    }
                }
                Err(e) => Err(format!("Net Error: {}", e)),
            }
        });

        handles.push(handle);
    }

    // 4. "Promise.all" - Await everyone
    // We loop through the handles and await them one by one.
    // Since they are already running in background, the order we await doesn't stop execution.
    for handle in handles {
        // handle.await returns a Result (in case the thread panicked)
        // The '?' unwraps the thread panic check.
        let res = handle.await?; 
        
        match res {
            Ok(todo) => println!("✅ [Task {}] {}", todo.id, todo.title),
            Err(e) => println!("❌ {}", e),
        }
    }

    Ok(())
}