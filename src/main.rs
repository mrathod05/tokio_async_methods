use tokio;
use tokio::time::{sleep, Duration};
use std::thread;
use std::time::Instant;
use log::{info, warn, error};

#[tokio::main]
async fn main() {
    // Initialize logger
    env_logger::init();

    println!("🚀 Starting Tokio Methods Demonstration\n");

    // Scenario 1: Using tokio::spawn for concurrent async tasks
    demonstrate_tokio_spawn().await;

    println!("\n  { } \n", "=".repeat(60));

    // Scenario 2: Using tokio::spawn_blocking for CPU-bound operations
    demonstrate_spawn_blocking().await;

    println!("\n  { } \n", "=".repeat(60));

    // Scenario 3: Using tokio::join! for waiting for all tasks
    demonstrate_tokio_join().await;

    println!("\n  { } \n", "=".repeat(60));

    // Scenario 4: Using tokio::select! for racing tasks
    demonstrate_tokio_select().await;

    println!("\n  { } \n", "=".repeat(60));

    // Scenario 5: Combined real-world example
    demonstrate_combined_scenario().await;
}

// 1. TOKIO::SPAWN - Independent concurrent tasks
async fn demonstrate_tokio_spawn() {
    println!("📦 TOKIO::SPAWN - For independent concurrent async tasks");
    println!("Use case: Multiple independent operations that don't need to wait for each other");

    let start = Instant::now();

    // Spawn multiple independent tasks
    let task1 = tokio::spawn(async {
        info!("[SPAWN-1] 🔄 Starting database query simulation");
        sleep(Duration::from_millis(1000)).await;
        info!("[SPAWN-1] ✅ Database query completed");
        "Database result"
    });

    let task2 = tokio::spawn(async {
        info!("[SPAWN-2] 🔄 Starting API call simulation");
        sleep(Duration::from_millis(800)).await;
        info!("[SPAWN-2] ✅ API call completed");
        "API response"
    });

    let task3 = tokio::spawn(async {
        info!("[SPAWN-3] 🔄 Starting file read simulation");
        sleep(Duration::from_millis(600)).await;
        info!("[SPAWN-3] ✅ File read completed");
        "File content"
    });

    // Tasks are running concurrently, we can do other work here
    info!("[MAIN] 🎯 All tasks spawned, doing other work while they run");
    sleep(Duration::from_millis(200)).await;
    info!("[MAIN] 🎯 Other work completed, now collecting results");

    // Collect results (tasks may have already finished)
    let result1 = task1.await.unwrap();
    let result2 = task2.await.unwrap();
    let result3 = task3.await.unwrap();

    println!("⏱️  Total time with spawn: {:?}", start.elapsed());
    println!("✅ Results: {}, {}, {}", result1, result2, result3);
    println!("🔍 Why spawn? Tasks run truly concurrently, can be collected in any order");
}

// 2. TOKIO::SPAWN_BLOCKING - For CPU-intensive or blocking operations
async fn demonstrate_spawn_blocking() {
    println!("🧮 TOKIO::SPAWN_BLOCKING - For CPU-bound or blocking operations");
    println!("Use case: Heavy computation or synchronous I/O that would block the async runtime");

    let start = Instant::now();

    // Simulate a CPU-intensive task that would block the async runtime
    let blocking_task = tokio::task::spawn_blocking(|| {
        info!("[BLOCKING] 🔥 Starting CPU-intensive calculation");
        let thread_id = thread::current().id();
        println!("[BLOCKING] 🧵 Running on a thread: {:?}", thread_id);

        // Simulate heavy computation (don't use async/await in spawn_blocking!)
        let mut sum = 0u64;
        for i in 0..10_000_000 {
            sum += i;
        }

        // Simulate synchronous file I/O
        thread::sleep(Duration::from_millis(500));

        info!("[BLOCKING] ✅ CPU-intensive task completed");
        sum
    });

    // Meanwhile, we can run async tasks
    let async_task = tokio::spawn(async {
        info!("[ASYNC] 🔄 Starting async operation during blocking task");
        sleep(Duration::from_millis(300)).await;
        info!("[ASYNC] ✅ Async operation completed");
        "Async result"
    });

    // Wait for both
    let (blocking_result, async_result) = tokio::join!(
        blocking_task,
        async_task
    );

    println!("⏱️  Total time with spawn_blocking: {:?}", start.elapsed());
    println!("✅ Blocking result: {:?}", blocking_result.unwrap());
    println!("✅ Async result: {:?}", async_result.unwrap());
    println!("🔍 Why spawn_blocking? Prevents blocking the async runtime with CPU/sync I/O");
}

// 3. TOKIO::JOIN! - Wait for ALL tasks to complete
async fn demonstrate_tokio_join() {
    println!("🤝 TOKIO::JOIN! - Wait for ALL tasks to complete");
    println!("Use case: When you need ALL results before proceeding");

    let start = Instant::now();

    // Using join! - all tasks must complete
    let (result1, result2, result3) = tokio::join!(
        async {
            info!("[JOIN-1] 🔄 Processing user data");
            sleep(Duration::from_millis(1200)).await;
            info!("[JOIN-1] ✅ User data processed");
            "User profile"
        },
        async {
            info!("[JOIN-2] 🔄 Validating permissions");
            sleep(Duration::from_millis(800)).await;
            info!("[JOIN-2] ✅ Permissions validated");
            "Access granted"
        },
        async {
            info!("[JOIN-3] 🔄 Loading preferences");
            sleep(Duration::from_millis(600)).await;
            info!("[JOIN-3] ✅ Preferences loaded");
            "User settings"
        }
    );

    println!("⏱️  Total time with join!: {:?}", start.elapsed());
    println!("✅ All results: {}, {}, {}", result1, result2, result3);
    println!("🔍 Why join!? When you need ALL results and they can run concurrently");
}

// 4. TOKIO::SELECT! - Race between tasks, first one wins
async fn demonstrate_tokio_select() {
    println!("🏁 TOKIO::SELECT! - Race between tasks, first wins");
    println!("Use case: When you want the first available result or handle multiple events");

    let start = Instant::now();

    tokio::select! {
        result = async {
            info!("[SELECT-1] 🔄 Trying primary data source");
            sleep(Duration::from_millis(1500)).await;
            info!("[SELECT-1] ✅ Primary data source responded");
            "Primary data"
        } => {
            println!("⏱️  Select completed in: {:?}", start.elapsed());
            println!("✅ Got result from primary source: {}", result);
        },
        
        result = async {
            info!("[SELECT-2] 🔄 Trying backup data source");
            sleep(Duration::from_millis(800)).await;
            info!("[SELECT-2] ✅ Backup data source responded");
            "Backup data"
        } => {
            println!("⏱️  Select completed in: {:?}", start.elapsed());
            println!("✅ Got result from backup source: {}", result);
        },
        
        result = async {
            info!("[SELECT-3] 🔄 Trying cache");
            sleep(Duration::from_millis(400)).await;
            info!("[SELECT-3] ✅ Cache responded");
            "Cached data"
        } => {
            println!("⏱️  Select completed in: {:?}", start.elapsed());
            println!("✅ Got result from cache: {}", result);
        },
        
        _ = sleep(Duration::from_millis(2000)) => {
            println!("⏱️  Select timed out in: {:?}", start.elapsed());
            println!("⚠️  All sources took too long, using default");
        }
    }

    println!("🔍 Why select!? When you want the FIRST result or need to handle timeouts");
}

// 5. COMBINED REAL-WORLD SCENARIO
async fn demonstrate_combined_scenario() {
    println!("🌍 COMBINED SCENARIO - Real-world web server request handler");
    println!("Simulating a complex web request that uses all methods appropriately");

    let start = Instant::now();

    // Step 1: Use spawn_blocking for auth verification (CPU intensive)
    let auth_task = tokio::task::spawn_blocking(|| {
        info!("[AUTH] 🔐 Verifying JWT token (CPU intensive)");
        thread::sleep(Duration::from_millis(300));
        info!("[AUTH] ✅ Token verified");
        true
    });

    // Step 2: Use select! to try multiple data sources with timeout
    let data_source = tokio::select! {
        result = async {
            info!("[DATA-PRIMARY] 🔄 Trying primary database");
            sleep(Duration::from_millis(1200)).await;
            info!("[DATA-PRIMARY] ✅ Primary database responded");
            "primary_data"
        } => result,
        
        result = async {
            info!("[DATA-CACHE] 🔄 Trying Redis cache");
            sleep(Duration::from_millis(400)).await;
            info!("[DATA-CACHE] ✅ Cache hit!");
            "cached_data"
        } => result,
        
        _ = sleep(Duration::from_millis(1000)) => {
            warn!("[DATA] ⚠️  Data sources timed out, using fallback");
            "fallback_data"
        }
    };

    // Step 3: Use join! to get related data concurrently
    let (user_profile, user_permissions, user_settings) = tokio::join!(
        async {
            info!("[PROFILE] 👤 Loading user profile");
            sleep(Duration::from_millis(300)).await;
            info!("[PROFILE] ✅ Profile loaded");
            "John Doe"
        },
        async {
            info!("[PERMISSIONS] 🔑 Loading user permissions");
            sleep(Duration::from_millis(250)).await;
            info!("[PERMISSIONS] ✅ Permissions loaded");
            vec!["read", "write"]
        },
        async {
            info!("[SETTINGS] ⚙️  Loading user settings");
            sleep(Duration::from_millis(200)).await;
            info!("[SETTINGS] ✅ Settings loaded");
            "dark_theme"
        }
    );

    // Step 4: Use spawn for logging (fire-and-forget)
    let _log_task = tokio::spawn(async move {
        info!("[AUDIT] 📝 Logging request (fire-and-forget)");
        sleep(Duration::from_millis(50)).await;
        info!("[AUDIT] ✅ Request logged");
    });

    // Wait for auth to complete
    let is_authenticated = auth_task.await.unwrap();

    println!("⏱️  Total request time: {:?}", start.elapsed());
    println!("✅ Authentication: {}", is_authenticated);
    println!("✅ Data source: {}", data_source);
    println!("✅ User: {} with permissions {:?}, theme: {}",
             user_profile, user_permissions, user_settings);

    // 🔥 Fire-and-forget handling decision:
    // Uncomment the line below if audit logging is critical and must complete.
    // Otherwise, leave it commented to run in background without awaiting.
    //
    // _log_task.await.unwrap();
    // ^ Uncomment this line if audit logging must complete before response.

    println!("\n🎯 METHOD SELECTION SUMMARY:");
    println!("├─ spawn_blocking: CPU-intensive auth verification");
    println!("├─ select!: Race between data sources with timeout");
    println!("├─ join!: Wait for all user-related data concurrently");
    println!("└─ spawn: Fire-and-forget audit logging");

}

// Additional utility functions to demonstrate error handling
#[allow(dead_code)]
async fn demonstrate_error_handling() {
    println!("🚨 ERROR HANDLING with different methods");

    // spawn with error handling
    let task = tokio::spawn(async {
        sleep(Duration::from_millis(100)).await;
        Result::<&str, &str>::Err("Task failed")
    });

    match task.await {
        Ok(Ok(result)) => println!("Task succeeded: {}", result),
        Ok(Err(e)) => error!("Task completed but returned error: {}", e),
        Err(e) => error!("Task panicked: {}", e),
    }

    // try_join! for error propagation
    let result = tokio::try_join!(
        async { Result::<&str, &str>::Ok("Success 1") },
        async { Result::<&str, &str>::Err("Failed 2") }
    );

    match result {
        Ok((r1, r2)) => println!("Both succeeded: {}, {}", r1, r2),
        Err(e) => error!("One failed: {}", e),
    }
}