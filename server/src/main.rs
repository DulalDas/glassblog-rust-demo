use axum::{http::header, routing::get, Json, Router};
use serde::Serialize;
use tower_http::{compression::CompressionLayer, services::ServeDir, set_header::SetResponseHeaderLayer};

#[derive(Serialize)]
struct Post { id: u32, cat: &'static str, title: &'static str, excerpt: &'static str, mins: u8, hue: u16 }

async fn posts() -> Json<Vec<Post>> {
    Json(vec![
        Post { id: 1, cat: "অ্যান্ড্রয়েড", title: "ফোনের ব্যাটারি বেশিক্ষণ টেকানোর ৭টি সেটিং", excerpt: "কোনো অ্যাপ ছাড়াই ফোনের সেটিং থেকে ব্যাটারি লাইফ বাড়ানোর সহজ উপায়।", mins: 5, hue: 205 },
        Post { id: 2, cat: "উইন্ডোজ", title: "পুরনো পিসি দ্রুত করার ফ্রি টুলস", excerpt: "ধীরগতির কম্পিউটারকে আবার চটপটে করার কিছু নিরাপদ উপায়।", mins: 6, hue: 275 },
        Post { id: 3, cat: "ইন্টারনেট", title: "ফ্রিতে নিজের ওয়েবসাইট বানানোর গাইড", excerpt: "ডোমেইন থেকে হোস্টিং, ধাপে ধাপে ব্যাখ্যা।", mins: 8, hue: 160 },
        Post { id: 4, cat: "সিকিউরিটি", title: "অ্যাকাউন্ট হ্যাক হওয়া ঠেকানোর সহজ নিয়ম", excerpt: "টু-ফ্যাক্টর অথেনটিকেশন চালু করার পুরো প্রক্রিয়া।", mins: 4, hue: 350 },
        Post { id: 5, cat: "ইনকাম", title: "ব্লগ থেকে আয়ের শুরুটা কীভাবে করবেন", excerpt: "নতুন ব্লগারদের জন্য বাস্তব ধাপ, কোনো বড় প্রতিশ্রুতি ছাড়া।", mins: 7, hue: 40 },
        Post { id: 6, cat: "অ্যান্ড্রয়েড", title: "স্ক্রিন রেকর্ডিং: ফোনে ফ্রিতে ভিডিও বানান", excerpt: "অতিরিক্ত অ্যাপ ছাড়াই ফোনের নিজস্ব রেকর্ডার ব্যবহারের নিয়ম।", mins: 3, hue: 205 },
        Post { id: 7, cat: "সিকিউরিটি", title: "ফেক লিংক চেনার ৫টি সহজ লক্ষণ", excerpt: "মেসেজে আসা সন্দেহজনক লিংকে ক্লিক করার আগে যা দেখবেন।", mins: 4, hue: 350 },
    ])
}

#[derive(Serialize)]
struct Stack { rust: Vec<&'static str>, not_rust: Vec<&'static str> }

async fn stack() -> Json<Stack> {
    Json(Stack {
        rust: vec![
            "Web server (Axum + Tokio): serves every file and these JSON APIs",
            "Card physics compiled to WebAssembly: swipe spring, inertia, rubber-band, depth sorting, tilt spring, moving-light spring, every 3D card matrix",
        ],
        not_rust: vec![
            "Reading touch/gyro input and writing Rust's numbers into CSS (JavaScript)",
            "Glass look and layout (HTML/CSS: blur, gradients, 3D transform rendering by the browser)",
        ],
    })
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8088);
    let dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "static".into());
    let app = Router::new()
        .route("/api/posts", get(posts))
        .route("/api/stack", get(stack))
        .route("/healthz", get(|| async { "ok" }))
        .fallback_service(ServeDir::new(dir))
        .layer(SetResponseHeaderLayer::overriding(header::X_CONTENT_TYPE_OPTIONS, header::HeaderValue::from_static("nosniff")))
        .layer(CompressionLayer::new());
    let l = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap();
    axum::serve(l, app).await.unwrap();
}
