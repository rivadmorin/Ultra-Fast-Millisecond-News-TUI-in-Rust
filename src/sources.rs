#[derive(Debug, Clone, Copy)]
pub struct FeedSource {
    pub url: &'static str,
    pub category: &'static str,
    pub source_name: &'static str,
}

pub fn get_sources() -> Vec<FeedSource> {
    let mut sources = vec![
        // ==========================================
        // INDONESIA CUSTOM ADDITIONS
        // ==========================================
        FeedSource {
            url: "https://news.google.com/rss/search?q=polri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Polri News",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mutasi+polri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Mutasi Polri",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=demo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Info Demo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=lalu+lintas&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Lalu Lintas",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=politik+indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Politik Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pengamanan+demo+polri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Pengamanan Demo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jalur+diblokir+OR+rekayasa+lalu+lintas+polri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Rekayasa Lintas",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jalan+ditutup+OR+jalur+terputus+OR+jalan+longsor+OR+banjir+jalan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Jalur Terhambat",
        },
        // ==========================================
        // GEOPOLITICS
        // ==========================================
        FeedSource {
            url: "https://news.google.com/rss/search?q=geopolitics&hl=en-US&gl=US&ceid=US:en",
            category: "Geopolitics",
            source_name: "Geopolitics News",
        },
        FeedSource {
            url: "https://www.foreignaffairs.com/feed",
            category: "Geopolitics",
            source_name: "Foreign Affairs",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=geopolitik&hl=id&gl=ID&ceid=ID:id",
            category: "Geopolitics",
            source_name: "Geopolitik Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=geopolitik+indonesia+OR+geopolitics+global&hl=id&gl=ID&ceid=ID:id",
            category: "Geopolitics",
            source_name: "Google News - Geopolitik",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+internasional+OR+kabar+dunia&hl=id&gl=ID&ceid=ID:id",
            category: "World",
            source_name: "Google News - Internasional",
        },
        // ==========================================
        // FINANCE ADDITIONAL STOCK FEEDS
        // ==========================================
        FeedSource {
            url: "https://news.google.com/rss/search?q=ihsg&hl=id&gl=ID&ceid=ID:id",
            category: "Finance",
            source_name: "IHSG Saham",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ipo+saham&hl=id&gl=ID&ceid=ID:id",
            category: "Finance",
            source_name: "IPO Saham",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dividen+saham&hl=id&gl=ID&ceid=ID:id",
            category: "Finance",
            source_name: "Dividen Saham",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=investasi+saham&hl=id&gl=ID&ceid=ID:id",
            category: "Finance",
            source_name: "Investasi Saham",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ihsg+hari+ini+OR+pergerakan+ihsg+OR+indeks+harga+saham+gabungan&hl=id&gl=ID&ceid=ID:id",
            category: "Finance",
            source_name: "Google News - IHSG Saham",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=stabilitas+pasar+saham+OR+stabilitas+pasar+modal+indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Finance",
            source_name: "Google News - Stabilitas Pasar",
        },
        FeedSource {
            url: "https://www.cnbcindonesia.com/market/rss",
            category: "Finance",
            source_name: "CNBC Indonesia - Market",
        },
        // ==========================================
        // AI
        // ==========================================
        FeedSource {
            url: "https://news.google.com/rss/search?q=kecerdasan+buatan+OR+artificial+intelligence+indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "AI",
            source_name: "Google News - AI Indonesia",
        },
        FeedSource {
            url: "https://www.wired.com/feed/tag/ai/latest/rss",
            category: "AI",
            source_name: "Wired - AI",
        },
        FeedSource {
            url: "https://id.techinasia.com/feed",
            category: "Tech",
            source_name: "Tech in Asia Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=agentic%20ai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - agentic ai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ai%20agent&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ai agent",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ai%20alignment&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ai alignment",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ai%20chip&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ai chip",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ai%20coding%20assistant&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ai coding assistant",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ai%20ethics&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ai ethics",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ai%20safety&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ai safety",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=anthropic&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - anthropic",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=approximate%20nearest%20neighbor&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - approximate nearest neighbor",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=artificial%20general%20intelligence&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - artificial general intelligence",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=autogen%20microsoft&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - autogen microsoft",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=autogpt&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - autogpt",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=autonomous%20agents&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - autonomous agents",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=awq%20quantization&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - awq quantization",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=babyagi&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - babyagi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bi%20encoders&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - bi encoders",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bitsandbytes&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - bitsandbytes",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=chainlit&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - chainlit",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=chromadb&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - chromadb",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=claude%20ai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - claude ai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cognitive%20architecture&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - cognitive architecture",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cohere&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - cohere",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cohere%20rerank&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - cohere rerank",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=computer%20vision&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - computer vision",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=coreml%20apple&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - coreml apple",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cosine%20similarity%20search&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - cosine similarity search",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=crewai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - crewai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cross%20encoders&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - cross encoders",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=deep%20learning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - deep learning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=deep%20reinforcement%20learning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - deep reinforcement learning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=deeplearning4j&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - deeplearning4j",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=deepmind&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - deepmind",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=diffusion%20models&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - diffusion models",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=elasticsearch%20vector%20search&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - elasticsearch vector search",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=exl2%20format&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - exl2 format",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=faiss%20facebook&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - faiss facebook",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=fine%20tuning%20llm&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - fine tuning llm",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gemini%20ai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - gemini ai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=generative%20ai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - generative ai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gguf%20format&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - gguf format",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gpt-4&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - gpt-4",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gptq%20quantization&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - gptq quantization",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gradio%20ui&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - gradio ui",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hnswlib&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - hnswlib",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hugging%20face&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - hugging face",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hugging%20face%20datasets&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - hugging face datasets",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hugging%20face%20spaces&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - hugging face spaces",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hugging%20face%20transformers&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - hugging face transformers",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hybrid%20search%20rag&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - hybrid search rag",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=keras&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - keras",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=langchain&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - langchain",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=langchain%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - langchain framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=large%20language%20models&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - large language models",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=llama%20index&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - llama index",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=llama%20meta&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - llama meta",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=llama.cpp&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - llama.cpp",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=lora%20fine%20tuning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - lora fine tuning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=machine%20learning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - machine learning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=machine%20learning%20engineering&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - machine learning engineering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=midjourney&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - midjourney",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=milvus%20vector%20database&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - milvus vector database",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=natural%20language%20processing&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - natural language processing",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=neural%20architecture&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - neural architecture",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=neural%20networks&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - neural networks",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ollama%20running%20local&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - ollama running local",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=onnx%20runtime&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - onnx runtime",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=openai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - openai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=openvino%20intel&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - openvino intel",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=peft%20library&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - peft library",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pgvector&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - pgvector",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=prompt%20engineering&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - prompt engineering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pytorch&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - pytorch",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=qdrant%20vector%20database&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - qdrant vector database",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=qlora%20fine%20tuning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - qlora fine tuning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=query%20expansion%20rag&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - query expansion rag",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=rag%20retrieval%20augmented%20generation&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - rag retrieval augmented generation",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=redis%20vector%20search&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - redis vector search",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=reinforcement%20learning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - reinforcement learning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=reranking%20search%20results&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - reranking search results",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=retrieval%20augmented%20generation%20rag&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - retrieval augmented generation rag",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=scikit-learn&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - scikit-learn",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=semantic%20kernel&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - semantic kernel",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=semantic%20routing&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - semantic routing",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sentence%20transformers&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - sentence transformers",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=speech%20recognition&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - speech recognition",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=stable%20diffusion&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - stable diffusion",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=streamlit%20ui&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - streamlit ui",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=supervised%20learning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - supervised learning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tensorflow&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - tensorflow",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tensorrt%20nvidia&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - tensorrt nvidia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=text%20to%20speech&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - text to speech",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tgi%20text%20generation%20inference&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - tgi text generation inference",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=transformers%20ai&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - transformers ai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=unsupervised%20learning&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - unsupervised learning",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vector%20database&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - vector database",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vector%20database%20pinecone&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - vector database pinecone",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vllm%20inference&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - vllm inference",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=weaviate%20vector%20database&hl=en-US&gl=US&ceid=US:en",
            category: "AI",
            source_name: "Google News AI - weaviate vector database",
        },
        // ==========================================
        // AUTO
        // ==========================================
        FeedSource {
            url: "https://www.autocar.co.uk/rss",
            category: "Auto",
            source_name: "Autocar RSS Feed",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/BmwBlog",
            category: "Auto",
            source_name: "BMWBLOG",
        },
        FeedSource {
            url: "https://www.carscoops.com/feed/",
            category: "Auto",
            source_name: "Carscoops",
        },
        FeedSource {
            url: "https://www.reddit.com/r/formula1/.rss",
            category: "Auto",
            source_name: "Formula 1",
        },
        FeedSource {
            url: "https://jalopnik.com/rss",
            category: "Auto",
            source_name: "Jalopnik - Obsessed with the culture of cars",
        },
        FeedSource {
            url: "https://www.caranddriver.com/rss/all.xml/",
            category: "Auto",
            source_name: "Latest Content - Car and Driver",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/speedhunters",
            category: "Auto",
            source_name: "Speedhunters",
        },
        FeedSource {
            url: "https://bringatrailer.com/feed/",
            category: "Auto",
            source_name: "The best vintage and classic cars for sale online | Bring a Trailer",
        },
        FeedSource {
            url: "https://www.thetruthaboutcars.com/feed/",
            category: "Auto",
            source_name: "TheTruthAboutCars",
        },
        // ==========================================
        // CRYPTO
        // ==========================================
        FeedSource {
            url: "https://feeds.simplecast.com/j5Cx9jps",
            category: "Crypto",
            source_name: "Bitcoin & Crypto Trading: Ledger Cast",
        },
        FeedSource {
            url: "https://medium.com/feed/buyucoin-talks",
            category: "Crypto",
            source_name: "BuyUcoin Talks - Medium",
        },
        FeedSource {
            url: "https://cointelegraph.com/rss",
            category: "Crypto",
            source_name: "Cointelegraph.com News",
        },
        FeedSource {
            url: "https://www.financemagnates.com/cryptocurrency/feed/",
            category: "Crypto",
            source_name: "CryptoCurrency – Finance Magnates | Financial and business news",
        },
        FeedSource {
            url: "https://techcrunch.com/tag/cryptocurrency/feed",
            category: "Crypto",
            source_name: "cryptocurrency | TechCrunch",
        },
        FeedSource {
            url: "https://cryptopotato.com/feed/",
            category: "Crypto",
            source_name: "CryptoPotato",
        },
        FeedSource {
            url: "https://dailycoin.com/feed/",
            category: "Crypto",
            source_name: "DailyCoin",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/lKmQDG9R",
            category: "Crypto",
            source_name: "Epicenter - Learn about Crypto, Blockchain, Ethereum, Bitcoin and Distributed Technologies",
        },
        FeedSource {
            url: "https://blog.ethereum.org/feed.xml",
            category: "Crypto",
            source_name: "Ethereum Foundation Blog",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=1inch%20aggregator&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - 1inch aggregator",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=1inch%20token&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - 1inch token",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=aave%20lending&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - aave lending",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=aave%20token&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - aave token",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=aerodrome%20finance&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - aerodrome finance",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=altlayer&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - altlayer",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=api3%20oracles&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - api3 oracles",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=arbitrum&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - arbitrum",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=arbitrum%20orbit&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - arbitrum orbit",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=avail%20da&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - avail da",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=avalanche%20avax&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - avalanche avax",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=balancer%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - balancer protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bancor%20bnt&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - bancor bnt",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bancor%20network&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - bancor network",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=base%20coinbase&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - base coinbase",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=binance&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - binance",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bitcoin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - bitcoin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bitcoin%20halving&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - bitcoin halving",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=blockchain&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - blockchain",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cardano&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - cardano",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=celestia%20da&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - celestia da",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=chainlink&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - chainlink",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=chainlink%20oracles&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - chainlink oracles",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=chronicle%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - chronicle protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=coinbase&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - coinbase",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=compound%20comp&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - compound comp",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=compound%20finance&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - compound finance",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=convex%20cvx&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - convex cvx",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cosmos%20atom&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - cosmos atom",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cowswap&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - cowswap",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cross%20chain%20bridge&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - cross chain bridge",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=crvusd%20curve&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - crvusd curve",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=crypto%20derivatives&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - crypto derivatives",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=crypto%20exchange&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - crypto exchange",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=crypto%20mining&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - crypto mining",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cryptocurrency%20regulation&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - cryptocurrency regulation",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=curve%20crv&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - curve crv",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=curve%20finance%20crv&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - curve finance crv",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dai%20stablecoin%20makerdao&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - dai stablecoin makerdao",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=decentralized%20identifiers&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - decentralized identifiers",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=defi%20decentralized%20finance&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - defi decentralized finance",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dogecoin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - dogecoin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dydx%20exchange&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - dydx exchange",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dydx%20token&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - dydx token",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=eigenDA&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - eigenDA",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=eigenlayer%20avs&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - eigenlayer avs",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=eigenlayer%20restaking&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - eigenlayer restaking",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ethena%20usde&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - ethena usde",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ether.fi&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - ether.fi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ethereum&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - ethereum",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ethereum%20gas&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - ethereum gas",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=fdusd&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - fdusd",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=frax%20ether%20frxeth&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - frax ether frxeth",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=frax%20finance%20fxks&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - frax finance fxks",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=frax%20usd%20fusd&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - frax usd fusd",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gho%20aave%20stablecoin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - gho aave stablecoin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gmx%20perpetual&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - gmx perpetual",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gmx%20token&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - gmx token",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jupiter%20aggregator%20solana&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - jupiter aggregator solana",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kelp%20dao&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - kelp dao",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kraken%20exchange&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - kraken exchange",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ledger%20wallet&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - ledger wallet",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=lido%20finance%20steth&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - lido finance steth",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=liquid%20staking&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - liquid staking",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=liquity%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - liquity protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=litecoin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - litecoin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=lusd%20liquity&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - lusd liquity",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=maker%20mkr&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - maker mkr",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=makerdao%20maker&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - makerdao maker",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=metamask&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - metamask",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=monero%20xmr&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - monero xmr",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=morpho%20blue&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - morpho blue",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=near%20da&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - near da",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=near%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - near protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nft%20non%20fungible%20token&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - nft non fungible token",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=optimism%20layer%202&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - optimism layer 2",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=optimism%20op%20stack&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - optimism op stack",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=optimistic%20rollups&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - optimistic rollups",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=orca%20dex%20solana&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - orca dex solana",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pancakeswap%20cake&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - pancakeswap cake",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pancakeswap%20dex&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - pancakeswap dex",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=paraswap&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - paraswap",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=polkadot&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - polkadot",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=polygon%20cdk&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - polygon cdk",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=polygon%20matic&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - polygon matic",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=proof%20of%20stake&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - proof of stake",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=proof%20of%20work&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - proof of work",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=puffer%20finance&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - puffer finance",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pyth%20network&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - pyth network",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pyusd%20paypal%20stablecoin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - pyusd paypal stablecoin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=raydium%20solana&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - raydium solana",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=real%20world%20assets%20tokenization&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - real world assets tokenization",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=redstone%20oracles&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - redstone oracles",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=renzo%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - renzo protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ripple%20xrp&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - ripple xrp",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=rocket%20pool%20rreth&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - rocket pool rreth",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sec%20crypto&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - sec crypto",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=shiba%20inu%20coin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - shiba inu coin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=smart%20contract&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - smart contract",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=solana&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - solana",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=spark%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - spark protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=stablecoin%20usdt&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - stablecoin usdt",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=stellar%20lumens&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - stellar lumens",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sushi%20token&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - sushi token",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sushiswap&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - sushiswap",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=swell%20network&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - swell network",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=synthetix%20protocol&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - synthetix protocol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=synthetix%20snx&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - synthetix snx",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=thorchain&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - thorchain",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tusd&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - tusd",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=uniswap&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - uniswap",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=uniswap%20v3%20v4&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - uniswap v3 v4",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=usdc%20circle&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - usdc circle",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=usdc%20circle%20stablecoin&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - usdc circle stablecoin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=usdt%20tether%20treasury&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - usdt tether treasury",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=velodrome%20finance&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - velodrome finance",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=web3&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - web3",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=web3%20gaming&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - web3 gaming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=yearn%20yfi&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - yearn yfi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=yield%20farming&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - yield farming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=zk%20rollups&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - zk rollups",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=zksync%20hyperchains&hl=en-US&gl=US&ceid=US:en",
            category: "Crypto",
            source_name: "Google News Crypto - zksync hyperchains",
        },
        FeedSource {
            url: "https://incrypted.net/feed/",
            category: "Crypto",
            source_name: "INCRYPTED",
        },
        FeedSource {
            url: "https://feed.podbean.com/nuggetsnews/feed.xml",
            category: "Crypto",
            source_name: "Interviews",
        },
        FeedSource {
            url: "https://www.newsbtc.com/feed/",
            category: "Crypto",
            source_name: "NewsBTC",
        },
        FeedSource {
            url: "https://anchor.fm/s/7d083a4/podcast/rss",
            category: "Crypto",
            source_name: "Stephan Livera Podcast",
        },
        FeedSource {
            url: "https://www.bitcoin.kn/feed/podcast/",
            category: "Crypto",
            source_name: "The Bitcoin Knowledge Podcast",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/xCQr3ykc",
            category: "Crypto",
            source_name: "The Bitcoin Podcast",
        },
        FeedSource {
            url: "https://themarketscompass.substack.com/feed",
            category: "Crypto",
            source_name: "The Market's Compass Technical View",
        },
        FeedSource {
            url: "https://feeds.soundcloud.com/users/soundcloud:users:844321453/sounds.rss",
            category: "Crypto",
            source_name: "Today in Web 3",
        },
        // ==========================================
        // ENTERTAINMENT
        // ==========================================
        FeedSource {
            url: "https://feeds2.feedburner.com/slashfilm",
            category: "Entertainment",
            source_name: "/Film",
        },
        FeedSource {
            url: "https://reddit.com/r/television/.rss",
            category: "Entertainment",
            source_name: "📺Television News and Discussion",
        },
        FeedSource {
            url: "https://www.aintitcool.com/node/feed/",
            category: "Entertainment",
            source_name: "Ain't It Cool News Feed",
        },
        FeedSource {
            url: "https://www.comingsoon.net/feed",
            category: "Entertainment",
            source_name: "ComingSoon.net – Movie Trailers, TV & Streaming News, and More",
        },
        FeedSource {
            url: "http://consequenceofsound.net/feed",
            category: "Entertainment",
            source_name: "Consequence",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/CrackedRSS",
            category: "Entertainment",
            source_name: "Cracked: All Posts",
        },
        FeedSource {
            url: "https://deadline.com/feed/",
            category: "Entertainment",
            source_name: "Deadline",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/Explosm",
            category: "Entertainment",
            source_name: "Explosm.net",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/failblog",
            category: "Entertainment",
            source_name: "FAIL Blog",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/icanhascheezburger",
            category: "Entertainment",
            source_name: "I Can Has Cheezburger?",
        },
        FeedSource {
            url: "https://www.indiewire.com/feed",
            category: "Entertainment",
            source_name: "IndieWire",
        },
        FeedSource {
            url: "https://www.reddit.com/r/wholesomememes/.rss",
            category: "Entertainment",
            source_name: "Internet for the Spirit",
        },
        FeedSource {
            url: "https://knowyourmeme.com/newsfeed.rss",
            category: "Entertainment",
            source_name: "Know Your Meme Newsfeed",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/metalinjection",
            category: "Entertainment",
            source_name: "Metal Injection",
        },
        FeedSource {
            url: "https://reddit.com/r/movies/.rss",
            category: "Entertainment",
            source_name: "Movie News and Discussion",
        },
        FeedSource {
            url: "https://www.bleedingcool.com/movies/feed/",
            category: "Entertainment",
            source_name: "Movies",
        },
        FeedSource {
            url: "https://www.musicbusinessworldwide.com/feed/",
            category: "Entertainment",
            source_name: "Music Business Worldwide",
        },
        FeedSource {
            url: "https://www.penny-arcade.com/feed",
            category: "Entertainment",
            source_name: "Penny Arcade",
        },
        FeedSource {
            url: "http://phdcomics.com/gradfeed.php",
            category: "Entertainment",
            source_name: "PHD Comics",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/blogspot/GlZMR",
            category: "Entertainment",
            source_name: "Rabbit Ramblings",
        },
        FeedSource {
            url: "http://pitchfork.com/rss/news",
            category: "Entertainment",
            source_name: "RSS: News",
        },
        FeedSource {
            url: "http://feed.songexploder.net/songexploder",
            category: "Entertainment",
            source_name: "Song Exploder",
        },
        FeedSource {
            url: "http://syndication.thedailywtf.com/TheDailyWtf",
            category: "Entertainment",
            source_name: "The Daily WTF",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/oatmealfeed",
            category: "Entertainment",
            source_name: "The Oatmeal - Comics by Matthew Inman",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/thetvaddict/AXob",
            category: "Entertainment",
            source_name: "the TV addict",
        },
        FeedSource {
            url: "https://www.bleedingcool.com/tv/feed/",
            category: "Entertainment",
            source_name: "TV",
        },
        FeedSource {
            url: "https://tvline.com/feed/",
            category: "Entertainment",
            source_name: "TVLine - All TV. No Interference. TV News & Spoilers by TVLine",
        },
        FeedSource {
            url: "https://variety.com/feed/",
            category: "Entertainment",
            source_name: "Variety",
        },
        // ==========================================
        // FINANCE
        // ==========================================
        FeedSource {
            url: "https://feeds.feedburner.com/AffordAnythingFeed",
            category: "Finance",
            source_name: "Afford Anything®",
        },
        FeedSource {
            url: "https://www.investing.com/rss/news.rss",
            category: "Finance",
            source_name: "All News",
        },
        FeedSource {
            url: "https://avc.com/feed/",
            category: "Finance",
            source_name: "AVC",
        },
        FeedSource {
            url: "https://feld.com/archives/tag/blog/feed",
            category: "Finance",
            source_name: "Blog on Feld Thoughts",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=Bloomberg",
            category: "Finance",
            source_name: "Bloomberg Originals",
        },
        FeedSource {
            url: "https://seekingalpha.com/market_currents.xml",
            category: "Finance",
            source_name: "Breaking News on Seeking Alpha",
        },
        FeedSource {
            url: "https://feeds2.feedburner.com/budgetsaresexy",
            category: "Finance",
            source_name: "Budgets Are Sexy",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=businessinsider",
            category: "Finance",
            source_name: "Business Insider",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/wgl4xEgL",
            category: "Finance",
            source_name: "EconTalk",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/entrepreneur/latest",
            category: "Finance",
            source_name: "Entrepreneur – Latest",
        },
        FeedSource {
            url: "https://feld.com/feed",
            category: "Finance",
            source_name: "Feld Thoughts",
        },
        FeedSource {
            url: "https://www.forbes.com/business/feed/",
            category: "Finance",
            source_name: "Forbes - Business",
        },
        FeedSource {
            url: "https://fortune.com/feed",
            category: "Finance",
            source_name: "Fortune | FORTUNE",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/Frugalwoods",
            category: "Finance",
            source_name: "Frugalwoods",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=GaryVaynerchuk",
            category: "Finance",
            source_name: "GaryVee",
        },
        FeedSource {
            url: "https://www.goodfinancialcents.com/feed/",
            category: "Finance",
            source_name: "Good Financial Cents®",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=amazon%20stock%20amzn&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - amazon stock amzn",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=apple%20stock%20aapl&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - apple stock aapl",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=asml%20stock&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - asml stock",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bear%20market&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - bear market",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berkshire%20hathaway%20brk&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - berkshire hathaway brk",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bombay%20stock%20exchange%20bse&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - bombay stock exchange bse",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bond%20market&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - bond market",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=broadcom%20stock%20avgo&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - broadcom stock avgo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bull%20market&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - bull market",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=corporate%20earnings%20reports&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - corporate earnings reports",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=costco%20stock%20cost&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - costco stock cost",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=deutsche%20borse&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - deutsche borse",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dividend%20stocks&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - dividend stocks",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dow%20jones%20industrial%20average&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - dow jones industrial average",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=eli%20lilly%20stock%20lly&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - eli lilly stock lly",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=etf%20exchange%20traded%20fund&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - etf exchange traded fund",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=euronext&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - euronext",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=exxon%20mobil%20xom&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - exxon mobil xom",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=federal%20reserve%20interest%20rates&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - federal reserve interest rates",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=fiscal%20policy&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - fiscal policy",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=global%20economic%20growth&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - global economic growth",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gold%20price&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - gold price",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=google%20stock%20goog&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - google stock goog",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=home%20depot%20hd&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - home depot hd",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hong%20kong%20stock%20exchange%20hkex&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - hong kong stock exchange hkex",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=inflation%20hedge&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - inflation hedge",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=inflation%20rate&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - inflation rate",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=investment%20banking&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - investment banking",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ipo%20initial%20public%20offering&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - ipo initial public offering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jpmorgan%20chase%20jpm&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - jpmorgan chase jpm",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=london%20stock%20exchange%20lse&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - london stock exchange lse",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mastercard%20stock%20ma&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - mastercard stock ma",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mergers%20and%20acquisitions&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - mergers and acquisitions",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=meta%20stock&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - meta stock",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=microsoft%20stock%20msft&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - microsoft stock msft",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mutual%20funds&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - mutual funds",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nasdaq%20composite&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - nasdaq composite",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=national%20stock%20exchange%20nse&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - national stock exchange nse",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nvidia%20stock%20nvda&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - nvidia stock nvda",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=oil%20price%20brent&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - oil price brent",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=options%20trading&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - options trading",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=oracle%20stock%20orcl&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - oracle stock orcl",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=private%20equity&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - private equity",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=procter%20gamble%20pg&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - procter gamble pg",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=quantitative%20easing&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - quantitative easing",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=recession%20risk&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - recession risk",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=shanghai%20stock%20exchange%20sse&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - shanghai stock exchange sse",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=short%20selling&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - short selling",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=six%20swiss%20exchange&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - six swiss exchange",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sp%20500%20index&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - sp 500 index",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=stock%20split&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - stock split",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tesla%20stock%20tsla&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - tesla stock tsla",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tokyo%20stock%20exchange%20tse&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - tokyo stock exchange tse",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=toronto%20stock%20exchange%20tsx&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - toronto stock exchange tsx",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=treasury%20yields&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - treasury yields",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=venture%20capital&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - venture capital",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=visa%20stock%20v&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - visa stock v",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=walmart%20stock%20wmt&hl=en-US&gl=US&ceid=US:en",
            category: "Finance",
            source_name: "Google News Finance - walmart stock wmt",
        },
        FeedSource {
            url: "http://feeds.harvardbusiness.org/harvardbusiness/ideacast",
            category: "Finance",
            source_name: "HBR IdeaCast",
        },
        FeedSource {
            url: "https://feeds.npr.org/510313/podcast.xml",
            category: "Finance",
            source_name: "How I Built This with Guy Raz",
        },
        FeedSource {
            url: "https://www.inc.com/rss/",
            category: "Finance",
            source_name: "Inc.com",
        },
        FeedSource {
            url: "http://investlikethebest.libsyn.com/rss",
            category: "Finance",
            source_name: "Invest Like the Best with Patrick O'Shaughnessy",
        },
        FeedSource {
            url: "https://www.learntotradethemarket.com/feed",
            category: "Finance",
            source_name: "Learn To Trade The Market",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/listen-money-matters",
            category: "Finance",
            source_name: "Listen Money Matters - Free your inner financial badass. All the stuff you should know about personal finance.",
        },
        FeedSource {
            url: "https://www.makingsenseofcents.com/feed",
            category: "Finance",
            source_name: "Making Sense Of Cents",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=marieforleo",
            category: "Finance",
            source_name: "Marie Forleo",
        },
        FeedSource {
            url: "https://rss.art19.com/masters-of-scale",
            category: "Finance",
            source_name: "Masters of Scale",
        },
        FeedSource {
            url: "https://www.moneycrashers.com/feed/",
            category: "Finance",
            source_name: "Money Crashers",
        },
        FeedSource {
            url: "https://rss.art19.com/money-for-the-rest-of-us",
            category: "Finance",
            source_name: "Money For the Rest of Us",
        },
        FeedSource {
            url: "https://moneysavingmom.com/feed/",
            category: "Finance",
            source_name: "Money Saving Mom®",
        },
        FeedSource {
            url: "https://www.moneyunder30.com/feed",
            category: "Finance",
            source_name: "Money Under 30",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/MoneyNing",
            category: "Finance",
            source_name: "MoneyNing",
        },
        FeedSource {
            url: "http://feeds.feedblitz.com/kitcesnerdseyeview&amp;x=1",
            category: "Finance",
            source_name: "Nerd's Eye View | Kitces.com",
        },
        FeedSource {
            url: "https://www.nerdwallet.com/blog/feed/",
            category: "Finance",
            source_name: "NerdWallet",
        },
        FeedSource {
            url: "https://reddit.com/r/personalfinance/.rss",
            category: "Finance",
            source_name: "Personal Finance",
        },
        FeedSource {
            url: "https://feeds.npr.org/510289/podcast.xml",
            category: "Finance",
            source_name: "Planet Money",
        },
        FeedSource {
            url: "https://www.producthunt.com/feed",
            category: "Finance",
            source_name: "Product Hunt — The best new products, every day",
        },
        FeedSource {
            url: "https://www.savingadvice.com/feed/",
            category: "Finance",
            source_name: "SavingAdvice.com Blog",
        },
        FeedSource {
            url: "https://www.sidehustlenation.com/feed",
            category: "Finance",
            source_name: "Side Hustle Nation",
        },
        FeedSource {
            url: "https://feeds2.feedburner.com/SmallBusinessTrends",
            category: "Finance",
            source_name: "Small Business Trends",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/smartpassiveincome",
            category: "Finance",
            source_name: "Smart Passive Income",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/somoney",
            category: "Finance",
            source_name: "So Money with Farnoosh Torabi",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/Mixergy-main-podcast",
            category: "Finance",
            source_name: "Startup Stories - Mixergy",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/clarkhoward",
            category: "Finance",
            source_name: "The Clark Howard Podcast",
        },
        FeedSource {
            url: "https://thecollegeinvestor.com/feed/",
            category: "Finance",
            source_name: "The College Investor",
        },
        FeedSource {
            url: "https://ducttape.libsyn.com/rss",
            category: "Finance",
            source_name: "The Duct Tape Marketing Podcast",
        },
        FeedSource {
            url: "https://www.intercom.com/blog/feed",
            category: "Finance",
            source_name: "The Intercom Blog",
        },
        FeedSource {
            url: "https://daveramsey.libsyn.com/rss",
            category: "Finance",
            source_name: "The Ramsey Show",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/stacking-benjamins",
            category: "Finance",
            source_name: "The Stacking Benjamins Show",
        },
        FeedSource {
            url: "https://startupjunkie.libsyn.com/rss",
            category: "Finance",
            source_name: "The Startup Junkies Podcast",
        },
        FeedSource {
            url: "https://rss.art19.com/tim-ferriss-show",
            category: "Finance",
            source_name: "The Tim Ferriss Show",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/venturebeat/SZYF",
            category: "Finance",
            source_name: "VentureBeat",
        },
        FeedSource {
            url: "https://wellkeptwallet.com/feed/",
            category: "Finance",
            source_name: "Well Kept Wallet",
        },
        FeedSource {
            url: "http://feeds.killeraces.com/wisebread",
            category: "Finance",
            source_name: "Wise Bread",
        },
        FeedSource {
            url: "https://finance.yahoo.com/news/rssindex",
            category: "Finance",
            source_name: "Yahoo Finance",
        },
        // ==========================================
        // GAMING
        // ==========================================
        FeedSource {
            url: "https://www.eurogamer.net/?format=rss",
            category: "Gaming",
            source_name: "Eurogamer.net Latest Articles Feed",
        },
        FeedSource {
            url: "https://www.gamespot.com/feeds/mashup/",
            category: "Gaming",
            source_name: "GameSpot - All Content",
        },
        FeedSource {
            url: "http://feeds.ign.com/ign/all",
            category: "Gaming",
            source_name: "IGN Articles",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/psblog",
            category: "Gaming",
            source_name: "PlayStation.Blog",
        },
        FeedSource {
            url: "https://www.reddit.com/r/gaming.rss",
            category: "Gaming",
            source_name: "r/gaming",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/RockPaperShotgun",
            category: "Gaming",
            source_name: "Rock, Paper, Shotgun",
        },
        FeedSource {
            url: "https://store.steampowered.com/feeds/news.xml",
            category: "Gaming",
            source_name: "Steam RSS News Feed",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/TheAncientGamingNoob",
            category: "Gaming",
            source_name: "The Ancient Gaming Noob",
        },
        FeedSource {
            url: "https://www.escapistmagazine.com/v2/feed/",
            category: "Gaming",
            source_name: "The Escapist",
        },
        FeedSource {
            url: "https://toucharcade.com/community/forums/-/index.rss",
            category: "Gaming",
            source_name: "TouchArcade - iPhone, iPad, Android Games Forum",
        },
        // ==========================================
        // INDONESIA
        // ==========================================
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+aceh&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Aceh",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sumatera+utara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sumatera Utara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sumatera+barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sumatera Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+riau&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Riau",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+kepulauan+riau&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Kepulauan Riau",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+jambi&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Jambi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+bengkulu&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Bengkulu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sumatera+selatan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sumatera Selatan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+bangka+belitung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Bangka Belitung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+lampung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Lampung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+banten&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Banten",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+jakarta&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - DKI Jakarta",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+jawa+barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Jawa Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+jawa+tengah&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Jawa Tengah",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+yogyakarta&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - DI Yogyakarta",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+jawa+timur&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Jawa Timur",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+bali&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Bali",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+nusa+tenggara+barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Nusa Tenggara Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+nusa+tenggara+timur&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Nusa Tenggara Timur",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+kalimantan+barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Kalimantan Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+kalimantan+tengah&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Kalimantan Tengah",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+kalimantan+selatan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Kalimantan Selatan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+kalimantan+timur&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Kalimantan Timur",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+kalimantan+utara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Kalimantan Utara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sulawesi+utara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sulawesi Utara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+gorontalo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Gorontalo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sulawesi+tengah&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sulawesi Tengah",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sulawesi+barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sulawesi Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sulawesi+selatan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sulawesi Selatan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+sulawesi+tenggara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Sulawesi Tenggara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+maluku&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Maluku",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+maluku+utara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Maluku Utara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+papua+barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Papua Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+papua&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Papua",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+papua+tengah&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Papua Tengah",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+papua+pegunungan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Papua Pegunungan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+papua+selatan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Papua Selatan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+papua+barat+daya&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Papua Barat Daya",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+surabaya&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Surabaya",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+bandung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Bandung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+medan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Medan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+makassar&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Makassar",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=berita+semarang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News - Semarang",
        },
        FeedSource {
            url: "https://www.antaranews.com/rss/terkini.xml",
            category: "Indonesia",
            source_name: "Antara Terkini",
        },
        FeedSource {
            url: "https://feeds.bbci.co.uk/indonesia/rss.xml",
            category: "Indonesia",
            source_name: "BBC Indonesia",
        },
        FeedSource {
            url: "https://www.cnbcindonesia.com/news/rss",
            category: "Indonesia",
            source_name: "CNBC Indonesia News",
        },
        FeedSource {
            url: "https://news.detik.com/berita/rss",
            category: "Indonesia",
            source_name: "Detik News",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Akulaku&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Akulaku",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ambon&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - ambon",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bali&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bali",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=balikpapan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - balikpapan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=banda%20aceh&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - banda aceh",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bandar%20lampung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bandar lampung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bandung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bandung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=banjarbaru&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - banjarbaru",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=banjarmasin&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - banjarmasin",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20CIMB%20Niaga&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank CIMB Niaga",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Danamon&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Danamon",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20DKI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank DKI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Indonesia%20BI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Indonesia BI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Jateng&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Jateng",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Jatim&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Jatim",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Mandiri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Mandiri",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Permata&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Permata",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bank%20Syariah%20Indonesia%20BSI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bank Syariah Indonesia BSI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=batu&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - batu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bau-bau&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bau-bau",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=BCA%20Bank%20Central%20Asia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - BCA Bank Central Asia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bekasi&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bekasi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=belitung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - belitung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bengkulu&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bengkulu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=biak&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - biak",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bitung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bitung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=BJB%20Bank%20Jawa%20Barat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - BJB Bank Jawa Barat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Blibli&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Blibli",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=blitar&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - blitar",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=BNI%20Bank%20Negara%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - BNI Bank Negara Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bogor&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bogor",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=borobudur&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - borobudur",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=BRI%20Bank%20Rakyat%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - BRI Bank Rakyat Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bromo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bromo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=BTPN&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - BTPN",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Bukalapak&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Bukalapak",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bunaken&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - bunaken",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=canggu&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - canggu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cilegon&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - cilegon",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cirebon&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - cirebon",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Dana%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Dana Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=denpasar&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - denpasar",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=depok&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - depok",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=derawan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - derawan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=DPR%20RI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - DPR RI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ekonomi%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - ekonomi indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=geopolitik%20asean&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - geopolitik asean",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gili%20trawangan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - gili trawangan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gorontalo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - gorontalo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=GoTo%20Gojek%20Tokopedia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - GoTo Gojek Tokopedia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hukum%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - hukum indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ijeh&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - ijeh",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=IKN%20Nusantara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - IKN Nusantara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Indosat%20Ooredoo%20Hutchison&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Indosat Ooredoo Hutchison",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Institut%20Teknologi%20Bandung%20ITB&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Institut Teknologi Bandung ITB",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Institut%20Teknologi%20Sepuluh%20Nember%20ITS&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Institut Teknologi Sepuluh Nember ITS",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=investasi%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - investasi indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=IPB%20University%20Bogor&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - IPB University Bogor",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jakarta&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - jakarta",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jambi&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - jambi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jayapura&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - jayapura",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jimbaran&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - jimbaran",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kecerdasan%20buatan%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kecerdasan buatan indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kediri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kediri",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kejahatan%20siber%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kejahatan siber indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kejaksaan%20Agung%20RI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kejaksaan Agung RI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20BUMN&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian BUMN",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20BUMN%20RI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian BUMN RI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20Kesehatan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian Kesehatan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20Keuangan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian Keuangan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20Keuangan%20RI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian Keuangan RI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20Luar%20Negeri&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian Luar Negeri",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20Pendidikan%20Kebudayaan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian Pendidikan Kebudayaan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kementerian%20Pertahanan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kementerian Pertahanan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kendari&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kendari",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kesehatan%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kesehatan indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Komisi%20Pemberantasan%20Korupsi%20KPK&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Komisi Pemberantasan Korupsi KPK",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Komisi%20Pemilihan%20Umum%20KPU&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Komisi Pemilihan Umum KPU",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=komodo%20island&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - komodo island",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kotamobagu&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kotamobagu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=KPK&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - KPK",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=krakatau&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - krakatau",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Kredivo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Kredivo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kripto%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kripto indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kupang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kupang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kuta&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - kuta",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=labuan%20bajo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - labuan bajo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=LinkAja&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - LinkAja",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=lombok&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - lombok",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=madiun&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - madiun",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Mahkamah%20Agung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Mahkamah Agung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Mahkamah%20Konstitusi%20MK&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Mahkamah Konstitusi MK",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=makassar&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - makassar",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=malang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - malang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=manado&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - manado",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=manokwari&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - manokwari",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mataram&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - mataram",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Maybank%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Maybank Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=medan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - medan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Mega%20Bank&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Mega Bank",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mentawai&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - mentawai",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=merauke&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - merauke",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=mimika&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - mimika",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nias&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - nias",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nusa%20dua&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - nusa dua",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nusa%20penida&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - nusa penida",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=OJK%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - OJK Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Otoritas%20Jasa%20Keuangan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Otoritas Jasa Keuangan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Ovo%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Ovo Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=padang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - padang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=palembang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - palembang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=palopo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - palopo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=palu&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - palu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pangkal%20pinang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - pangkal pinang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Panin%20Bank&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Panin Bank",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=parepare&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - parepare",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pasuruan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - pasuruan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pekalongan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - pekalongan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pekanbaru&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - pekanbaru",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pendidikan%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - pendidikan indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Pertamina%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Pertamina Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=PLN%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - PLN Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Polda%20Metro%20Jaya&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Polda Metro Jaya",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=politik%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - politik indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Polri%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Polri Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pontianak&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - pontianak",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=prambanan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - prambanan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=probolinggo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - probolinggo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=purwokerto&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - purwokerto",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=raja%20ampat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - raja ampat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=regional%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - regional indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=rinjani&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - rinjani",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=saham%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - saham indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=samarinda&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - samarinda",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=samosir&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - samosir",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sanur&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - sanur",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=semarang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - semarang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=serang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - serang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ShopeePay%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - ShopeePay Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=singkawang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - singkawang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Smartfren&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Smartfren",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sorong&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - sorong",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=surabaya&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - surabaya",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=surakarta%20solo&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - surakarta solo",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tangerang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - tangerang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tanjung%20pinang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - tanjung pinang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tarakan&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - tarakan",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tegal&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - tegal",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=teknologi%20indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - teknologi indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Telkom%20Indonesia&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Telkom Indonesia",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ternate&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - ternate",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tidore&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - tidore",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Tiket.com&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Tiket.com",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=TNI%20Angkatan%20Darat&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - TNI Angkatan Darat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=TNI%20Angkatan%20Laut&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - TNI Angkatan Laut",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=TNI%20Angkatan%20Udara&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - TNI Angkatan Udara",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=toba&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - toba",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=toba%20lake&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - toba lake",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tomohon&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - tomohon",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Traveloka&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Traveloka",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ubud&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - ubud",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Airlangga%20Unair&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Airlangga Unair",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Bina%20Nusantara%20Binus&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Bina Nusantara Binus",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Brawijaya%20UB&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Brawijaya UB",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Diponegoro%20Undip&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Diponegoro Undip",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Gadjah%20Mada%20UGM&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Gadjah Mada UGM",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Hasanuddin%20Unhas&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Hasanuddin Unhas",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Indonesia%20UI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Indonesia UI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Islam%20Indonesia%20UII&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Islam Indonesia UII",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Muhammadiyah%20Malang&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Muhammadiyah Malang",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Muhammadiyah%20Yogyakarta&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Muhammadiyah Yogyakarta",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Padjadjaran%20Unpad&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Padjadjaran Unpad",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Pendidikan%20Indonesia%20UPI&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Pendidikan Indonesia UPI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Sebelas%20Maret%20UNS&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Sebelas Maret UNS",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Sumatera%20Utara%20USU&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Sumatera Utara USU",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Telkom%20Bandung&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Telkom Bandung",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=Universitas%20Udayana%20Unud&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - Universitas Udayana Unud",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=wakatobi&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - wakatobi",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=wamena&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - wamena",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=XL%20Axiata&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - XL Axiata",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=yogyakarta&hl=id&gl=ID&ceid=ID:id",
            category: "Indonesia",
            source_name: "Google News ID - yogyakarta",
        },
        FeedSource {
            url: "https://lapi.kumparan.com/v2.0/rss/",
            category: "Indonesia",
            source_name: "Kumparan RSS",
        },
        FeedSource {
            url: "https://feed.liputan6.com/rss/news",
            category: "Indonesia",
            source_name: "Liputan6 News",
        },
        FeedSource {
            url: "https://mediaindonesia.com/feed/all",
            category: "Indonesia",
            source_name: "Media Indonesia",
        },
        FeedSource {
            url: "https://www.republika.co.id/rss/",
            category: "Indonesia",
            source_name: "Republika Online",
        },
        FeedSource {
            url: "https://www.sindonews.com/feed",
            category: "Indonesia",
            source_name: "Sindonews",
        },
        FeedSource {
            url: "https://www.suara.com/rss",
            category: "Indonesia",
            source_name: "Suara.com",
        },
        FeedSource {
            url: "https://rss.tempo.co/nasional",
            category: "Indonesia",
            source_name: "Tempo Nasional",
        },
        FeedSource {
            url: "https://www.tribunnews.com/rss",
            category: "Indonesia",
            source_name: "Tribunnews.com",
        },
        FeedSource {
            url: "https://www.voaindonesia.com/api/z-gq-y-g-qy",
            category: "Indonesia",
            source_name: "VOA Indonesia",
        },
        // ==========================================
        // LIFESTYLE
        // ==========================================
        FeedSource {
            url: "https://iso.500px.com/feed/",
            category: "Lifestyle",
            source_name: "500px",
        },
        FeedSource {
            url: "https://aestasbookblog.com/feed/",
            category: "Lifestyle",
            source_name: "Aestas Book Blog",
        },
        FeedSource {
            url: "https://www.atlasobscura.com/feeds/latest",
            category: "Lifestyle",
            source_name: "Atlas Obscura - Latest Articles and Places",
        },
        FeedSource {
            url: "https://www.elle.com/rss/beauty.xml/",
            category: "Lifestyle",
            source_name: "Beauty - ELLE",
        },
        FeedSource {
            url: "https://hackaday.com/blog/feed/",
            category: "Lifestyle",
            source_name: "Blog – Hackaday",
        },
        FeedSource {
            url: "https://bookriot.com/feed/",
            category: "Lifestyle",
            source_name: "BOOK RIOT",
        },
        FeedSource {
            url: "https://centsationalstyle.com/feed/",
            category: "Lifestyle",
            source_name: "Centsational Style",
        },
        FeedSource {
            url: "http://rss.cnn.com/rss/cnn_travel.rss",
            category: "Lifestyle",
            source_name: "CNN.com - RSS Channel - App Travel Section",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/DigitalPhotographySchool",
            category: "Lifestyle",
            source_name: "Digital Photography School",
        },
        FeedSource {
            url: "http://feeds2.feedburner.com/EverythingEverywhere/",
            category: "Lifestyle",
            source_name: "Everything Everywhere",
        },
        FeedSource {
            url: "https://www.fashionbeans.com/rss-feed/?category=fashion",
            category: "Lifestyle",
            source_name: "Fashion",
        },
        FeedSource {
            url: "https://www.elle.com/rss/fashion.xml/",
            category: "Lifestyle",
            source_name: "Fashion - ELLE",
        },
        FeedSource {
            url: "https://www.theguardian.com/fashion/rss",
            category: "Lifestyle",
            source_name: "Fashion | The Guardian",
        },
        FeedSource {
            url: "https://fashionista.com/.rss/excerpt/beauty",
            category: "Lifestyle",
            source_name: "Fashionista Full",
        },
        FeedSource {
            url: "https://fashionista.com/.rss/excerpt/",
            category: "Lifestyle",
            source_name: "Fashionista Full",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/frmheadtotoe",
            category: "Lifestyle",
            source_name: "From Head To Toe",
        },
        FeedSource {
            url: "https://rss.acast.com/harrypottersacredtext",
            category: "Lifestyle",
            source_name: "Harry Potter and the Sacred Text",
        },
        FeedSource {
            url: "https://www.ikeahackers.net/feed",
            category: "Lifestyle",
            source_name: "IKEA Hackers",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/intothegloss/oqoU",
            category: "Lifestyle",
            source_name: "Into The Gloss - Beauty Tips, Trends, And Product Reviews",
        },
        FeedSource {
            url: "https://www.kirkusreviews.com/feeds/rss/",
            category: "Lifestyle",
            source_name: "Kirkus Reviews",
        },
        FeedSource {
            url: "https://www.whowhatwear.com/rss",
            category: "Lifestyle",
            source_name: "Latest from Who What Wear",
        },
        FeedSource {
            url: "https://www.lightstalking.com/feed/",
            category: "Lifestyle",
            source_name: "Light Stalking",
        },
        FeedSource {
            url: "https://www.livelifetravel.world/feed/",
            category: "Lifestyle",
            source_name: "Live Life Travel",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/MillionMileSecrets",
            category: "Lifestyle",
            source_name: "Million Mile Secrets",
        },
        FeedSource {
            url: "https://www.newinbooks.com/feed/",
            category: "Lifestyle",
            source_name: "NewInBooks",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/FashionandStyle.xml",
            category: "Lifestyle",
            source_name: "NYT > Style",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Travel.xml",
            category: "Lifestyle",
            source_name: "NYT > Travel",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/OneBigPhoto",
            category: "Lifestyle",
            source_name: "One Big Photo",
        },
        FeedSource {
            url: "https://petapixel.com/feed/",
            category: "Lifestyle",
            source_name: "PetaPixel",
        },
        FeedSource {
            url: "https://www.popsugar.com/beauty/feed",
            category: "Lifestyle",
            source_name: "POPSUGAR Beauty",
        },
        FeedSource {
            url: "https://www.popsugar.com/fashion/feed",
            category: "Lifestyle",
            source_name: "POPSUGAR Fashion",
        },
        FeedSource {
            url: "https://www.refinery29.com/beauty/rss.xml",
            category: "Lifestyle",
            source_name: "Refinery29",
        },
        FeedSource {
            url: "https://www.refinery29.com/fashion/rss.xml",
            category: "Lifestyle",
            source_name: "Refinery29",
        },
        FeedSource {
            url: "https://reddit.com/r/books/.rss",
            category: "Lifestyle",
            source_name: "So many books, so little time",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/blogspot/WOBq",
            category: "Lifestyle",
            source_name: "Strobist",
        },
        FeedSource {
            url: "https://stuckincustoms.com/feed/",
            category: "Lifestyle",
            source_name: "Stuck in Customs",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=ECastee",
            category: "Lifestyle",
            source_name: "TFIL (Traveling to EVERY COUNTRY in A-Z Order)",
        },
        FeedSource {
            url: "https://thebeautylookbook.com/feed",
            category: "Lifestyle",
            source_name: "The Beauty Look Book",
        },
        FeedSource {
            url: "https://www.bostonglobe.com/rss/bigpicture",
            category: "Lifestyle",
            source_name: "The Boston Globe",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/thepointsguy",
            category: "Lifestyle",
            source_name: "The Points Guy Articles",
        },
        FeedSource {
            url: "https://www.theguardian.com/uk/travel/rss",
            category: "Lifestyle",
            source_name: "Travel | The Guardian",
        },
        FeedSource {
            url: "https://www.nomadicmatt.com/travel-blog/feed/",
            category: "Lifestyle",
            source_name: "Travel Blog -",
        },
        FeedSource {
            url: "https://www.traveldudes.com/feed/",
            category: "Lifestyle",
            source_name: "Travel Dudes",
        },
        FeedSource {
            url: "https://www.wonderhowto.com/rss.xml",
            category: "Lifestyle",
            source_name: "WonderHowTo",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/yankodesign",
            category: "Lifestyle",
            source_name: "Yanko Design",
        },
        // ==========================================
        // SCIENCE
        // ==========================================
        FeedSource {
            url: "http://feeds.feedburner.com/ConservationInternationalBlog",
            category: "Science",
            source_name: "\"Human Nature\" Blog Feed",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/archidose",
            category: "Science",
            source_name: "A Weekly Dose of Architecture Books",
        },
        FeedSource {
            url: "https://www.activewild.com/feed/",
            category: "Science",
            source_name: "Active Wild",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/Archdaily",
            category: "Science",
            source_name: "ArchDaily Global",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=ArchitecturalDigest",
            category: "Science",
            source_name: "Architectural Digest",
        },
        FeedSource {
            url: "https://www.architecturaldigest.com/feed/rss",
            category: "Science",
            source_name: "Architectural Digest",
        },
        FeedSource {
            url: "https://www.designboom.com/architecture/feed/",
            category: "Science",
            source_name: "architecture archives | designboom | architecture & design magazine",
        },
        FeedSource {
            url: "https://www.dezeen.com/architecture/feed/",
            category: "Science",
            source_name: "Architecture news and projects | Dezeen",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCwmZiChSryoWQCZMIQezgTg",
            category: "Science",
            source_name: "BBC Earth",
        },
        FeedSource {
            url: "https://rss.acast.com/bbcearthpodcast",
            category: "Science",
            source_name: "BBC Earth Podcast",
        },
        FeedSource {
            url: "http://feeds.bbci.co.uk/news/science_and_environment/rss.xml",
            category: "Science",
            source_name: "BBC News",
        },
        FeedSource {
            url: "https://bionicplanet.libsyn.com/rss",
            category: "Science",
            source_name: "Bionic Planet: Reversing Climate Change by Restoring Nature",
        },
        FeedSource {
            url: "https://www.pbs.org/wnet/nature/blog/feed/",
            category: "Science",
            source_name: "Blog | Nature | PBS",
        },
        FeedSource {
            url: "https://markavery.info/blog/feed/",
            category: "Science",
            source_name: "BLOG POSTS – Mark Avery",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCam5sCp6mzGBcn8ZBB2RBJg",
            category: "Science",
            source_name: "Conservation International",
        },
        FeedSource {
            url: "https://design-milk.com/category/architecture/feed/",
            category: "Science",
            source_name: "Design MilkArchitecture, Architectural Designs, and House Designs | Design Milk",
        },
        FeedSource {
            url: "https://podcasts.files.bbci.co.uk/p002w557.rss",
            category: "Science",
            source_name: "Discovery",
        },
        FeedSource {
            url: "https://theconversation.com/au/environment/articles.atom",
            category: "Science",
            source_name: "Environment + Energy – The Conversation",
        },
        FeedSource {
            url: "https://www.theguardian.com/us/environment/rss",
            category: "Science",
            source_name: "Environment | The Guardian",
        },
        FeedSource {
            url: "https://timesofindia.indiatimes.com/rssfeeds/2647163.cms",
            category: "Science",
            source_name: "Environment News, Earth News, Global Warming, Wild Life, Carbon Trading, Climate Business, Climate Change & Pollution News",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCSyg9cb3Iq-NtlbxqNB9wGw",
            category: "Science",
            source_name: "Explore Oceans",
        },
        FeedSource {
            url: "https://focusingonwildlife.com/news/feed/",
            category: "Science",
            source_name: "Focusing on Wildlife",
        },
        FeedSource {
            url: "https://www.omnycontent.com/d/playlist/aaea4e69-af51-495e-afc9-a9760146922b/2a195077-f014-41d2-8313-ab190186b4c2/277bcd5c-0a05-4c14-8ba6-ab190186b4d5/podcast.rss",
            category: "Science",
            source_name: "Gastropod",
        },
        FeedSource {
            url: "https://www.goodgoodgood.co/articles/rss.xml",
            category: "Science",
            source_name: "Good Good Good",
        },
        FeedSource {
            url: "https://feeds.npr.org/510308/podcast.xml",
            category: "Science",
            source_name: "Hidden Brain",
        },
        FeedSource {
            url: "https://feeds.npr.org/510307/podcast.xml",
            category: "Science",
            source_name: "Invisibilia",
        },
        FeedSource {
            url: "https://www.space.com/feeds/all",
            category: "Science",
            source_name: "Latest from Space.com",
        },
        FeedSource {
            url: "https://www.sciencedaily.com/rss/all.xml",
            category: "Science",
            source_name: "Latest Science News -- ScienceDaily",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=livingbigtinyhouse",
            category: "Science",
            source_name: "Living Big In A Tiny House",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCRZPkuHwaoKwTP3CYPdVldg",
            category: "Science",
            source_name: "Love Nature",
        },
        FeedSource {
            url: "https://www.nasa.gov/rss/dyn/breaking_news.rss",
            category: "Science",
            source_name: "NASA",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCpVm7bg6pXKo1Pr6k5kxG9A",
            category: "Science",
            source_name: "National Geographic",
        },
        FeedSource {
            url: "https://www.nature.com/nature.rss",
            category: "Science",
            source_name: "Nature",
        },
        FeedSource {
            url: "http://feeds.nature.com/nature/rss/current?x=1",
            category: "Science",
            source_name: "Nature",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCcBp_9YPyma4c3HTadmRJ3Q",
            category: "Science",
            source_name: "Nature on PBS",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UC7c8mE90qCtu11z47U0KErg",
            category: "Science",
            source_name: "nature video",
        },
        FeedSource {
            url: "https://www.newscientist.com/subject/space/feed/",
            category: "Science",
            source_name: "New Scientist - Space",
        },
        FeedSource {
            url: "https://feeds.npr.org/1025/rss.xml",
            category: "Science",
            source_name: "NPR Topics: Environment",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Climate.xml",
            category: "Science",
            source_name: "NYT > Climate and Environment",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Science.xml",
            category: "Science",
            source_name: "NYT > Science",
        },
        FeedSource {
            url: "https://phys.org/rss-feed/",
            category: "Science",
            source_name: "Phys.org - latest science and technology news stories",
        },
        FeedSource {
            url: "https://www.popsci.com/arcio/rss/",
            category: "Science",
            source_name: "Popular Science",
        },
        FeedSource {
            url: "https://www.prakati.in/feed/",
            category: "Science",
            source_name: "Prakati India",
        },
        FeedSource {
            url: "https://probablyscience.libsyn.com/rss",
            category: "Science",
            source_name: "Probably Science",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCbq-4OJxnziD3awH-aTezeA",
            category: "Science",
            source_name: "Real Wild",
        },
        FeedSource {
            url: "https://reddit.com/r/science/.rss",
            category: "Science",
            source_name: "Reddit Science",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/y1LF_sn2",
            category: "Science",
            source_name: "Sawbones: A Marital Tour of Misguided Medicine",
        },
        FeedSource {
            url: "https://www.wired.com/feed/category/science/latest/rss",
            category: "Science",
            source_name: "Science Latest",
        },
        FeedSource {
            url: "https://shirtloadsofscience.libsyn.com/rss",
            category: "Science",
            source_name: "Shirtloads of Science",
        },
        FeedSource {
            url: "https://www.theguardian.com/science/space/rss",
            category: "Science",
            source_name: "Space | The Guardian",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=spacexchannel",
            category: "Science",
            source_name: "SpaceX",
        },
        FeedSource {
            url: "https://naturecanada.ca/category/news/blog/feed/",
            category: "Science",
            source_name: "Stories Archives - Nature Canada",
        },
        FeedSource {
            url: "https://pa.tedcdn.com/feeds/talks.rss",
            category: "Science",
            source_name: "TED Talks Daily",
        },
        FeedSource {
            url: "https://archpaper.com/feed",
            category: "Science",
            source_name: "The Architect’s Newspaper",
        },
        FeedSource {
            url: "https://podcasts.files.bbci.co.uk/b00snr0w.rss",
            category: "Science",
            source_name: "The Infinite Monkey Cage",
        },
        FeedSource {
            url: "https://www.thewildlifeindia.com/feeds/posts/default",
            category: "Science",
            source_name: "The Wildlife India",
        },
        FeedSource {
            url: "https://www.vox.com/rss/energy-and-environment/index.xml",
            category: "Science",
            source_name: "Vox",
        },
        FeedSource {
            url: "https://www.theguardian.com/environment/wildlife/rss",
            category: "Science",
            source_name: "Wildlife | The Guardian",
        },
        // ==========================================
        // SECURITY
        // ==========================================
        FeedSource {
            url: "https://techcrunch.com/tag/cybersecurity/feed/",
            category: "Security",
            source_name: "cybersecurity | TechCrunch",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/cyberwire-daily-podcast",
            category: "Security",
            source_name: "CyberWire Daily",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/darknethackers",
            category: "Security",
            source_name: "Darknet – Hacking Tools, Hacker News & Cyber Security",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/darknetdiaries",
            category: "Security",
            source_name: "Darknet Diaries",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=advanced%20persistent%20threat&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - advanced persistent threat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cartel&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - cartel",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=corporate%20fraud&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - corporate fraud",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=court%20trial&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - court trial",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=critical%20infrastructure%20hack&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - critical infrastructure hack",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cryptocurrency%20scam&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - cryptocurrency scam",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cyber%20crime&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - cyber crime",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cyber%20espionage&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - cyber espionage",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=dark%20web%20market&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - dark web market",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=data%20breach&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - data breach",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ddos%20attack&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - ddos attack",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=drug%20trafficking&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - drug trafficking",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=fbi%20investigation&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - fbi investigation",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=financial%20fraud&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - financial fraud",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hacktivism&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - hacktivism",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=human%20trafficking&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - human trafficking",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=identity%20fraud&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - identity fraud",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=identity%20theft&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - identity theft",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=incident%20response&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - incident response",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=insider%20threat&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - insider threat",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=insider%20trading&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - insider trading",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=interpol&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - interpol",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=law%20enforcement&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - law enforcement",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=malware%20campaign&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - malware campaign",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=malware%20security&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - malware security",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=money%20laundering&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - money laundering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=organized%20crime&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - organized crime",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=phishing%20attack&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - phishing attack",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=phishing%20campaign&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - phishing campaign",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=police%20raid&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - police raid",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ponzi%20scheme&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - ponzi scheme",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=prosecution&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - prosecution",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ransomware%20attack&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - ransomware attack",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ransomware%20group&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - ransomware group",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=smuggling&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - smuggling",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=social%20engineering&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - social engineering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=state%20sponsored%20hacking&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - state sponsored hacking",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vulnerability%20exploit&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - vulnerability exploit",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=white%20collar%20crime&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - white collar crime",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=zero%20day%20exploit&hl=en-US&gl=US&ceid=US:en",
            category: "Security",
            source_name: "Google News Crime - zero day exploit",
        },
        FeedSource {
            url: "http://googleonlinesecurity.blogspot.com/atom.xml",
            category: "Security",
            source_name: "Google Online Security Blog",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/hacking-humans",
            category: "Security",
            source_name: "Hacking Humans",
        },
        FeedSource {
            url: "https://audioboom.com/channels/4991893.rss",
            category: "Security",
            source_name: "ISF Podcast",
        },
        FeedSource {
            url: "http://krebsonsecurity.com/feed/",
            category: "Security",
            source_name: "Krebs on Security",
        },
        FeedSource {
            url: "https://risky.biz/feeds/risky-business",
            category: "Security",
            source_name: "Risky Business",
        },
        FeedSource {
            url: "http://securityaffairs.co/wordpress/feed",
            category: "Security",
            source_name: "Security Affairs",
        },
        FeedSource {
            url: "http://www.smashingsecurity.com/rss",
            category: "Security",
            source_name: "Smashing Security",
        },
        FeedSource {
            url: "http://thehackernews.com/feeds/posts/default",
            category: "Security",
            source_name: "The Hacker News",
        },
        FeedSource {
            url: "http://feeds.soundcloud.com/users/soundcloud:users:261098918/sounds.rss",
            category: "Security",
            source_name: "The Privacy, Security, & OSINT Show",
        },
        FeedSource {
            url: "http://www.theregister.co.uk/security/headlines.atom",
            category: "Security",
            source_name: "www.theregister.com - Articles",
        },
        // ==========================================
        // SPORTS
        // ==========================================
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCL5YbN5WLFD8dLIegT5QAbA",
            category: "Sports",
            source_name: "agadmator's Chess Channel",
        },
        FeedSource {
            url: "https://feeds.bbci.co.uk/sport/football/rss.xml",
            category: "Sports",
            source_name: "BBC Sport",
        },
        FeedSource {
            url: "http://feeds.bbci.co.uk/sport/rss.xml",
            category: "Sports",
            source_name: "BBC Sport",
        },
        FeedSource {
            url: "http://feeds.bbci.co.uk/sport/cricket/rss.xml",
            category: "Sports",
            source_name: "BBC Sport",
        },
        FeedSource {
            url: "http://feeds.bbci.co.uk/sport/tennis/rss.xml",
            category: "Sports",
            source_name: "BBC Sport",
        },
        FeedSource {
            url: "https://betterchess.net/feed/",
            category: "Sports",
            source_name: "Better Chess",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/cantbowlcantthrow",
            category: "Sports",
            source_name: "Can't Bowl Can't Throw Cricket Show",
        },
        FeedSource {
            url: "https://www.theguardian.com/sport/chess/rss",
            category: "Sports",
            source_name: "Chess | The Guardian",
        },
        FeedSource {
            url: "https://en.chessbase.com/feed",
            category: "Sports",
            source_name: "Chess News",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UC6HDXr-sNPnWLF_Q-y3KduA",
            category: "Sports",
            source_name: "Chess Talk",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=wwwChesscom",
            category: "Sports",
            source_name: "Chess.com",
        },
        FeedSource {
            url: "https://www.chess.com/rss/news",
            category: "Sports",
            source_name: "Chess.com News",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=chess24media",
            category: "Sports",
            source_name: "chess24",
        },
        FeedSource {
            url: "https://www.chessable.com/blog/feed/",
            category: "Sports",
            source_name: "Chessable Blog",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCIsEhwBMPkRHsEgqYAPQHsA",
            category: "Sports",
            source_name: "ChessBase India",
        },
        FeedSource {
            url: "http://rss.cnn.com/rss/edition_tennis.rss",
            category: "Sports",
            source_name: "CNN.com - RSS Channel - Sport - Tennis",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCSRQXk5yErn4e14vN76upOw",
            category: "Sports",
            source_name: "Cricbuzz",
        },
        FeedSource {
            url: "https://www.theroar.com.au/cricket/feed/",
            category: "Sports",
            source_name: "Cricket – The Roar",
        },
        FeedSource {
            url: "https://www.theguardian.com/sport/cricket/rss",
            category: "Sports",
            source_name: "Cricket | The Guardian",
        },
        FeedSource {
            url: "http://www.espncricinfo.com/rss/content/story/feeds/0.xml",
            category: "Sports",
            source_name: "Cricket news from ESPN Cricinfo.com",
        },
        FeedSource {
            url: "https://timesofindia.indiatimes.com/rssfeeds/54829575.cms",
            category: "Sports",
            source_name: "Cricket News Today, Latest Cricket Updates, Cricket Live Score, Upcoming Matches | Times of India",
        },
        FeedSource {
            url: "https://www.wisden.com/feed",
            category: "Sports",
            source_name: "Cricket News: Stories, Features, Interviews, Opinion, Reports | Wisden",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=cricketaustraliatv",
            category: "Sports",
            source_name: "cricket.com.au",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=ecbcricket",
            category: "Sports",
            source_name: "England & Wales Cricket Board",
        },
        FeedSource {
            url: "https://feed.podbean.com/essentialtennis/feed.xml",
            category: "Sports",
            source_name: "Essential Tennis Podcast - Instruction, Lessons, Tips",
        },
        FeedSource {
            url: "https://www.theguardian.com/football/rss",
            category: "Sports",
            source_name: "Football | The Guardian",
        },
        FeedSource {
            url: "https://www.thehindu.com/sport/football/feeder/default.rss",
            category: "Sports",
            source_name: "Football News, Football Scores, Premier League, La Liga, ISL | The Hindu",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/ndtvsports-cricket",
            category: "Sports",
            source_name: "NDTV News Search Records Found 1000",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Sports.xml",
            category: "Sports",
            source_name: "NYT > Sports",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Soccer.xml",
            category: "Sports",
            source_name: "NYT > Sports > Soccer",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Tennis.xml",
            category: "Sports",
            source_name: "NYT > Sports > Tennis",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCiWrjBhlICf_L_RK5y6Vrxw",
            category: "Sports",
            source_name: "Pakistan Cricket",
        },
        FeedSource {
            url: "https://www.perfect-tennis.com/feed/",
            category: "Sports",
            source_name: "Perfect Tennis",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/BLU4811105299",
            category: "Sports",
            source_name: "Perpetual Chess Podcast",
        },
        FeedSource {
            url: "https://www.theguardian.com/uk/sport/rss",
            category: "Sports",
            source_name: "Sport | The Guardian",
        },
        FeedSource {
            url: "https://sports.yahoo.com/rss/",
            category: "Sports",
            source_name: "Sports",
        },
        FeedSource {
            url: "http://feeds.skynews.com/feeds/rss/sports.xml",
            category: "Sports",
            source_name: "Sports News - Latest Sports and Football News | Sky News",
        },
        FeedSource {
            url: "https://timesofindia.indiatimes.com/rssfeeds/4719148.cms",
            category: "Sports",
            source_name: "Sports News: Cricket Live Scorecard, Latest Cricket News, Football, NBA, NFL, WWE, NHL, MLB News & More",
        },
        FeedSource {
            url: "https://www.sportskeeda.com/feed",
            category: "Sports",
            source_name: "Sportskeeda",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=TheOfficialSLC",
            category: "Sports",
            source_name: "Sri Lanka Cricket",
        },
        FeedSource {
            url: "https://podcasts.files.bbci.co.uk/p02gsrmh.rss",
            category: "Sports",
            source_name: "Stumped",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/ESP9247246951",
            category: "Sports",
            source_name: "Switch Hit Podcast",
        },
        FeedSource {
            url: "https://podcasts.files.bbci.co.uk/p02pcb4w.rss",
            category: "Sports",
            source_name: "Tailenders",
        },
        FeedSource {
            url: "https://www.theguardian.com/sport/tennis/rss",
            category: "Sports",
            source_name: "Tennis | The Guardian",
        },
        FeedSource {
            url: "https://www.thehindu.com/sport/tennis/feeder/default.rss",
            category: "Sports",
            source_name: "Tennis News, Updates, Tennis Scores, ATP, WTA, Grand Slams | The Hindu",
        },
        FeedSource {
            url: "https://podcasts.files.bbci.co.uk/p02nrsl2.rss",
            category: "Sports",
            source_name: "Test Match Special",
        },
        FeedSource {
            url: "https://theweekinchess.com/twic-rss-feed",
            category: "Sports",
            source_name: "The Week in Chess",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=thechesswebsite",
            category: "Sports",
            source_name: "thechesswebsite",
        },
        FeedSource {
            url: "https://www.espn.com/espn/rss/tennis/news",
            category: "Sports",
            source_name: "www.espn.com - TENNIS",
        },
        FeedSource {
            url: "https://www.espn.com/espn/rss/news",
            category: "Sports",
            source_name: "www.espn.com - TOP",
        },
        // ==========================================
        // TECH
        // ==========================================
        FeedSource {
            url: "https://9to5mac.com/feed",
            category: "Tech",
            source_name: "9to5Mac",
        },
        FeedSource {
            url: "https://albertodebortoli.com/rss/",
            category: "Tech",
            source_name: "Alberto De Bortoli",
        },
        FeedSource {
            url: "https://feeds.twit.tv/aaa.xml",
            category: "Tech",
            source_name: "All About Android (Audio)",
        },
        FeedSource {
            url: "https://www.relay.fm/analogue/feed",
            category: "Tech",
            source_name: "Analog(ue)",
        },
        FeedSource {
            url: "https://blog.google/products/android/rss",
            category: "Tech",
            source_name: "Android",
        },
        FeedSource {
            url: "https://www.reddit.com/r/android/.rss",
            category: "Tech",
            source_name: "Android",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=AndroidAuthority",
            category: "Tech",
            source_name: "Android Authority",
        },
        FeedSource {
            url: "https://www.androidauthority.com/feed",
            category: "Tech",
            source_name: "Android Authority",
        },
        FeedSource {
            url: "https://androidauthority.libsyn.com/rss",
            category: "Tech",
            source_name: "Android Authority Podcast",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/AndroidCentralPodcast",
            category: "Tech",
            source_name: "Android Central Podcast",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=androiddevelopers",
            category: "Tech",
            source_name: "Android Developers",
        },
        FeedSource {
            url: "https://medium.com/feed/androiddevelopers",
            category: "Tech",
            source_name: "Android Developers - Medium",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/blogspot/androiddevelopersbackstage",
            category: "Tech",
            source_name: "Android Developers Backstage",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/blogspot/hsDu",
            category: "Tech",
            source_name: "Android Developers Blog",
        },
        FeedSource {
            url: "https://medium.com/feed/mindorks/tagged/android",
            category: "Tech",
            source_name: "Android in MindOrks on Medium",
        },
        FeedSource {
            url: "https://medium.com/feed/airbnb-engineering/tagged/android",
            category: "Tech",
            source_name: "Android in The Airbnb Tech Blog on Medium",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/AndroidPolice",
            category: "Tech",
            source_name: "Android Police",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=Apple",
            category: "Tech",
            source_name: "Apple",
        },
        FeedSource {
            url: "https://www.apple.com/newsroom/rss-feed.rss",
            category: "Tech",
            source_name: "Apple Newsroom",
        },
        FeedSource {
            url: "https://appleinsider.com/rss/news/",
            category: "Tech",
            source_name: "AppleInsider News",
        },
        FeedSource {
            url: "http://feeds.arstechnica.com/arstechnica/index",
            category: "Tech",
            source_name: "Ars Technica - All content",
        },
        FeedSource {
            url: "https://www.smashingmagazine.com/feed",
            category: "Tech",
            source_name: "Articles on Smashing Magazine — For Web Designers And Developers",
        },
        FeedSource {
            url: "https://benoitpasquier.com/index.xml",
            category: "Tech",
            source_name: "Benoit Pasquier",
        },
        FeedSource {
            url: "https://medium.com/feed/better-programming",
            category: "Tech",
            source_name: "Better Programming - Medium",
        },
        FeedSource {
            url: "https://anchor.fm/s/4495abac/podcast/rss",
            category: "Tech",
            source_name: "Blind Android Users Podcast",
        },
        FeedSource {
            url: "https://swiftrocks.com/rss.xml",
            category: "Tech",
            source_name: "Bruno Rocha",
        },
        FeedSource {
            url: "https://www.relay.fm/clockwise/feed",
            category: "Tech",
            source_name: "Clockwise",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=CNETTV",
            category: "Tech",
            source_name: "CNET",
        },
        FeedSource {
            url: "https://www.cnet.com/rss/news/",
            category: "Tech",
            source_name: "CNET",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/codinghorror",
            category: "Tech",
            source_name: "Coding Horror",
        },
        FeedSource {
            url: "https://blog.jetbrains.com/blog/feed",
            category: "Tech",
            source_name: "Company | The JetBrains Blog",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/TechCrunch",
            category: "Tech",
            source_name: "Crunch Hype",
        },
        FeedSource {
            url: "https://css-tricks.com/feed/",
            category: "Tech",
            source_name: "CSS-Tricks",
        },
        FeedSource {
            url: "https://www.cultofandroid.com/feed",
            category: "Tech",
            source_name: "Cult of Android",
        },
        FeedSource {
            url: "https://www.cultofmac.com/feed",
            category: "Tech",
            source_name: "Cult of Mac",
        },
        FeedSource {
            url: "https://blog.danlew.net/rss/",
            category: "Tech",
            source_name: "Dan Lew Codes",
        },
        FeedSource {
            url: "https://davidwalsh.name/feed",
            category: "Tech",
            source_name: "David Walsh Blog",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/dLRotFGk",
            category: "Tech",
            source_name: "Developer Tea",
        },
        FeedSource {
            url: "https://reddit.com/r/androiddev.rss",
            category: "Tech",
            source_name: "Developing Android Apps",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?channel_id=UCKubKoe1CBw_-n_GXetEQbg",
            category: "Tech",
            source_name: "droidcon SF",
        },
        FeedSource {
            url: "https://www.engadget.com/rss.xml",
            category: "Tech",
            source_name: "Engadget - Technology News & Expert Reviews",
        },
        FeedSource {
            url: "https://engineering.fb.com/feed/",
            category: "Tech",
            source_name: "Engineering at Meta",
        },
        FeedSource {
            url: "https://slack.engineering/feed",
            category: "Tech",
            source_name: "Engineering at Slack",
        },
        FeedSource {
            url: "https://codeascraft.com/feed/atom/",
            category: "Tech",
            source_name: "Etsy Engineering | Code as Craft",
        },
        FeedSource {
            url: "https://feeds.twit.tv/floss.xml",
            category: "Tech",
            source_name: "FLOSS Weekly (Audio)",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/LpAGSLnY",
            category: "Tech",
            source_name: "Fragmented - AI Developer Podcast",
        },
        FeedSource {
            url: "https://about.gitlab.com/atom.xml",
            category: "Tech",
            source_name: "GitLab",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/GDBcode",
            category: "Tech",
            source_name: "Google Developers Blog",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=amd%20cpu&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - amd cpu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=angular%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - angular framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ant%20design&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - ant design",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=arduino&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - arduino",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=arm%20architecture&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - arm architecture",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=assembly%20language&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - assembly language",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=astro%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - astro framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=babel%20js&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - babel js",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bazel%20build%20system&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - bazel build system",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=binary%20analysis&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - binary analysis",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bootstrap%20css&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - bootstrap css",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=bun%20runtime&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - bun runtime",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=c%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - c programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=c%2B%2B%20programming%20language&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - c++ programming language",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=canvas%20api&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - canvas api",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cargo%20package%20manager&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - cargo package manager",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cassandra&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - cassandra",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=chakra%20UI&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - chakra UI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=clojure%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - clojure programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cmake%20build%20system&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - cmake build system",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=compiler%20engineering&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - compiler engineering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=computer%20architecture&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - computer architecture",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cryptography&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - cryptography",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=css%20architecture&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - css architecture",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=cuda%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - cuda programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=deno%20runtime&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - deno runtime",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=directx&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - directx",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=elasticsearch&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - elasticsearch",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=elixir%20programming%20language&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - elixir programming language",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=embedded%20linux&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - embedded linux",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=erlang%20OTP&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - erlang OTP",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=esbuild&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - esbuild",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=eslint%20linting&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - eslint linting",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=f%23%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - f# programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=firmware%20development&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - firmware development",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=foundation%20css&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - foundation css",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=fpga%20verilog&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - fpga verilog",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=freertos&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - freertos",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=functional%20programming%20language&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - functional programming language",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=garbage%20collection%20algorithms&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - garbage collection algorithms",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gatsby%20js&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - gatsby js",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=gradle%20build&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - gradle build",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=graphql&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - graphql",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=grpc&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - grpc",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=haskell%20programming%20language&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - haskell programming language",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=hdl%20hardware%20description%20language&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - hdl hardware description language",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=industrial%20automation&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - industrial automation",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=influxdb&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - influxdb",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=intel%20cpu&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - intel cpu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=interpreters%20and%20compilers&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - interpreters and compilers",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=just%20in%20time%20compilation&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - just in time compilation",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=jwt&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - jwt",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=kernel%20development&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - kernel development",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=lisp%20dialect&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - lisp dialect",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=makefiles&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - makefiles",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=material%20UI&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - material UI",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=maven%20build%20tool&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - maven build tool",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=memory%20management&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - memory management",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=microcontroller%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - microcontroller programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=neo4j&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - neo4j",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=next%20js%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - next js framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ninja%20build&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - ninja build",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=npm%20package%20manager&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - npm package manager",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nuxt%20js&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - nuxt js",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=nvidia%20gpu&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - nvidia gpu",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=oauth&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - oauth",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ocaml%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - ocaml programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=opencl&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - opencl",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=opengl&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - opengl",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=operating%20system%20design&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - operating system design",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=paradigms%20of%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - paradigms of programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=parcel%20bundler&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - parcel bundler",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pip%20package%20manager&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - pip package manager",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=plc%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - plc programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=pnpm%20package%20manager&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - pnpm package manager",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=postcss&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - postcss",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=prettier%20formatting&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - prettier formatting",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=prolog%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - prolog programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=qwik%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - qwik framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=racket%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - racket programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=raspberry%20pi%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - raspberry pi programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=remix%20run&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - remix run",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=rest%20api&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - rest api",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=reverse%20engineering&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - reverse engineering",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=risc-v&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - risc-v",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=rollup%20js&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - rollup js",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=rtos%20real%20time%20operating%20system&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - rtos real time operating system",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sass%20css&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - sass css",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sbt%20build&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - sbt build",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=scala%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - scala programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=scheme%20lisp&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - scheme lisp",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=shader%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - shader programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=solid%20js&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - solid js",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=ssl%20tls&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - ssl tls",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=svelte%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - svelte framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=sveltekit&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - sveltekit",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=svg%20graphics&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - svg graphics",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=systemverilog&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - systemverilog",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=tailwind%20css%20framework&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - tailwind css framework",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=turbopack&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - turbopack",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=typescript%20compiler&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - typescript compiler",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=verilog%20hdl&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - verilog hdl",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vhdl%20programming&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - vhdl programming",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vite%20bundler&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - vite bundler",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vue%20js&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - vue js",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=vulkan%20graphics%20api&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - vulkan graphics api",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=webgl&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - webgl",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=webpack%20bundler&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - webpack bundler",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=x86%20architecture&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - x86 architecture",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=yarn%20package%20manager&hl=en-US&gl=US&ceid=US:en",
            category: "Tech",
            source_name: "Google News Tech - yarn package manager",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=GoogleTechTalks",
            category: "Tech",
            source_name: "Google TechTalks",
        },
        FeedSource {
            url: "https://www.gsmarena.com/rss-news-reviews.php3",
            category: "Tech",
            source_name: "GSMArena.com - Latest articles",
        },
        FeedSource {
            url: "https://news.ycombinator.com/rss",
            category: "Tech",
            source_name: "Hacker News",
        },
        FeedSource {
            url: "https://medium.com/feed/hackernoon",
            category: "Tech",
            source_name: "HackerNoon.com - Medium",
        },
        FeedSource {
            url: "https://handstandsam.com/feed/",
            category: "Tech",
            source_name: "Handstand Sam",
        },
        FeedSource {
            url: "https://feeds.simplecast.com/gvtxUiIf",
            category: "Tech",
            source_name: "Hanselminutes with Scott Hanselman",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/TheiPhoneBlog",
            category: "Tech",
            source_name: "iMore - The #1 iPhone, iPad, and iPod touch blog",
        },
        FeedSource {
            url: "https://feed.infoq.com",
            category: "Tech",
            source_name: "InfoQ",
        },
        FeedSource {
            url: "https://jakewharton.com/atom.xml",
            category: "Tech",
            source_name: "Jake Wharton",
        },
        FeedSource {
            url: "https://feeds.feedburner.com/JustCreativeDesignBlog",
            category: "Tech",
            source_name: "JUST™ Creative",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?playlist_id=PLQ176FUIyIUa6SChjajjVc-LMzxWiz6dy",
            category: "Tech",
            source_name: "Kotlin",
        },
        FeedSource {
            url: "http://feeds.androidcentral.com/androidcentral",
            category: "Tech",
            source_name: "Latest from Android Central",
        },
        FeedSource {
            url: "https://developer.apple.com/news/rss/news.rss",
            category: "Tech",
            source_name: "Latest News - Apple Developer",
        },
        FeedSource {
            url: "https://lifehacker.com/rss",
            category: "Tech",
            source_name: "Lifehacker",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=LinusTechTips",
            category: "Tech",
            source_name: "Linus Tech Tips",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=macrumors",
            category: "Tech",
            source_name: "MacRumors",
        },
        FeedSource {
            url: "http://feeds.macrumors.com/MacRumors-Mac",
            category: "Tech",
            source_name: "MacRumors: Mac News and Rumors - Mac Blog",
        },
        FeedSource {
            url: "https://www.macstories.net/feed",
            category: "Tech",
            source_name: "MacStories",
        },
        FeedSource {
            url: "https://www.macworld.com/index.rss",
            category: "Tech",
            source_name: "Macworld",
        },
        FeedSource {
            url: "https://marco.org/rss",
            category: "Tech",
            source_name: "Marco.org",
        },
        FeedSource {
            url: "https://www.youtube.com/feeds/videos.xml?user=marquesbrownlee",
            category: "Tech",
            source_name: "Marques Brownlee",
        },
        FeedSource {
            url: "http://feeds.mashable.com/Mashable",
            category: "Tech",
            source_name: "Mashable",
        },
        FeedSource {
            url: "https://mobilea11y.com/index.xml",
            category: "Tech",
            source_name: "Mobile A11y",
        },
        FeedSource {
            url: "https://www.nngroup.com/feed/rss/",
            category: "Tech",
            source_name: "NN/g latest articles and announcements",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/Technology.xml",
            category: "Tech",
            source_name: "NYT > Technology",
        },
        FeedSource {
            url: "https://okkotlin.com/rss.xml",
            category: "Tech",
            source_name: "OkKotlin",
        },
        FeedSource {
            url: "https://oleb.net/blog/atom.xml",
            category: "Tech",
            source_name: "Ole Begemann",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/osxdaily",
            category: "Tech",
            source_name: "OS X Daily",
        },
        FeedSource {
            url: "https://buffer.com/resources/overflow/rss/",
            category: "Tech",
            source_name: "Overflow - Buffer Resources",
        },
        FeedSource {
            url: "https://overreacted.io/rss.xml",
            category: "Tech",
            source_name: "overreacted — A blog by Dan Abramov",
        },
        FeedSource {
            url: "http://feeds2.feedburner.com/AndroidPhoneFans",
            category: "Tech",
            source_name: "Phandroid",
        },
        FeedSource {
            url: "https://proandroiddev.com/feed",
            category: "Tech",
            source_name: "ProAndroidDev - Medium",
        },
        FeedSource {
            url: "https://www.thecrazyprogrammer.com/category/programming/feed",
            category: "Tech",
            source_name: "Programming Archives - The Crazy Programmer",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/ProgrammingThrowdown",
            category: "Tech",
            source_name: "Programming Throwdown",
        },
        FeedSource {
            url: "https://readwrite.com/feed/",
            category: "Tech",
            source_name: "ReadWrite",
        },
        FeedSource {
            url: "https://feeds.megaphone.fm/replyall",
            category: "Tech",
            source_name: "Reply All",
        },
        FeedSource {
            url: "https://robertheaton.com/feed.xml",
            category: "Tech",
            source_name: "Robert Heaton | Blog",
        },
        FeedSource {
            url: "https://www.relay.fm/rocket/feed",
            category: "Tech",
            source_name: "Rocket",
        },
        FeedSource {
            url: "http://feeds.hanselman.com/ScottHanselman",
            category: "Tech",
            source_name: "Scott Hanselman's Blog",
        },
        FeedSource {
            url: "https://gosink.in/rss/",
            category: "Tech",
            source_name: "Sink In - Tech Learnings",
        },
        FeedSource {
            url: "http://rss.slashdot.org/Slashdot/slashdotMain",
            category: "Tech",
            source_name: "Slashdot",
        },
        FeedSource {
            url: "https://feeds.fireside.fm/sdt/rss",
            category: "Tech",
            source_name: "Software Defined Talk",
        },
        FeedSource {
            url: "http://feeds.feedburner.com/se-radio",
            category: "Tech",
            source_name: "Software Engineering Radio - The Podcast for Professional Software Developers",
        },
        FeedSource {
            url: "https://developers.soundcloud.com/blog/blog.rss",
            category: "Tech",
            source_name: "SoundCloud Backstage Blog",
        },
        FeedSource {
            url: "https://labs.spotify.com/feed/",
            category: "Tech",
            source_name: "Spotify Engineering",
        },
    ];

    let extra_feeds = vec![
        // World
        FeedSource {
            url: "https://feeds.bbci.co.uk/news/world/rss.xml",
            category: "World",
            source_name: "BBC News World",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=reuters%20world&hl=en-US&gl=US&ceid=US:en",
            category: "World",
            source_name: "Reuters World News",
        },
        FeedSource {
            url: "https://www.aljazeera.com/xml/rss/all.xml",
            category: "World",
            source_name: "Al Jazeera English",
        },
        FeedSource {
            url: "https://rss.nytimes.com/services/xml/rss/nyt/World.xml",
            category: "World",
            source_name: "NYT World News",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=global+headlines&hl=en-US&gl=US&ceid=US:en",
            category: "World",
            source_name: "Google News - Global Headlines",
        },
        // Legal
        FeedSource {
            url: "https://news.google.com/rss/search?q=supreme+court&hl=en-US&gl=US&ceid=US:en",
            category: "Legal",
            source_name: "Supreme Court News",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=reuters+legal&hl=en-US&gl=US&ceid=US:en",
            category: "Legal",
            source_name: "Reuters Legal",
        },
        FeedSource {
            url: "https://www.legalcheek.com/feed/",
            category: "Legal",
            source_name: "Legal Cheek (UK)",
        },
        FeedSource {
            url: "https://news.google.com/rss/search?q=legal+news+lawsuits&hl=en-US&gl=US&ceid=US:en",
            category: "Legal",
            source_name: "Google News - Legal & Lawsuits",
        },
        // Health
        FeedSource { url: "https://tools.cdc.gov/api/v2/resources/media/132668.rss", category: "Health", source_name: "CDC News" },
        FeedSource { url: "https://news.google.com/rss/search?q=healthline&hl=en-US&gl=US&ceid=US:en", category: "Health", source_name: "Healthline" },
        FeedSource { url: "https://news.google.com/rss/search?q=reuters+health&hl=en-US&gl=US&ceid=US:en", category: "Health", source_name: "Reuters Health" },
        FeedSource { url: "https://news.google.com/rss/search?q=world+health+organization+who&hl=en-US&gl=US&ceid=US:en", category: "Health", source_name: "World Health Organization News" },

        // Sports Direct Feeds
        FeedSource { url: "https://www.cnnindonesia.com/olahraga/rss", category: "Sports", source_name: "CNN Indonesia Olahraga" },
        FeedSource { url: "https://www.antaranews.com/rss/olahraga.xml", category: "Sports", source_name: "Antara News Olahraga" },
        FeedSource { url: "https://rss.tempo.co/sport", category: "Sports", source_name: "Tempo Sport" },
        FeedSource { url: "https://www.republika.co.id/rss/sepakbola", category: "Sports", source_name: "Republika Bola" },
        FeedSource { url: "https://soccer.sindonews.com/rss", category: "Sports", source_name: "Sindonews Soccer" },
        FeedSource { url: "https://sports.sindonews.com/rss", category: "Sports", source_name: "Sindonews Sports" },
        FeedSource { url: "https://www.espn.com/espn/rss/news", category: "Sports", source_name: "ESPN Top" },
        FeedSource { url: "https://www.espn.com/espn/rss/nfl/news", category: "Sports", source_name: "ESPN NFL" },
        FeedSource { url: "https://www.espn.com/espn/rss/nba/news", category: "Sports", source_name: "ESPN NBA" },
        FeedSource { url: "https://www.espn.com/espn/rss/mlb/news", category: "Sports", source_name: "ESPN MLB" },
        FeedSource { url: "https://www.espn.com/espn/rss/nhl/news", category: "Sports", source_name: "ESPN NHL" },
        FeedSource { url: "https://sports.yahoo.com/rss/", category: "Sports", source_name: "Yahoo Sports" },
        FeedSource { url: "http://feeds.bbci.co.uk/sport/football/rss.xml", category: "Sports", source_name: "BBC Sport Football" },
        FeedSource { url: "https://www.skysports.com/rss/12040", category: "Sports", source_name: "Sky Sports Football" },
        FeedSource { url: "https://api.foxsports.com/v2/content/optimized-rss?partnerKey=MB0Wehpmuj2lUhuRhQaafhBjAJqaPU244mlTDK1i&size=30", category: "Sports", source_name: "Fox Sports" },
    ];
    for feed in extra_feeds {
        sources.push(feed);
    }

    let indonesia_kws = vec![
        "jakarta",
        "surabaya",
        "bandung",
        "medan",
        "semarang",
        "makassar",
        "palembang",
        "tangerang",
        "bekasi",
        "depok",
        "cilegon",
        "serang",
        "denpasar",
        "yogyakarta",
        "solo",
        "malang",
        "balikpapan",
        "samarinda",
        "banjarmasin",
        "pontianak",
        "manado",
        "jayapura",
        "ambon",
        "kupang",
        "mataram",
        "aceh",
        "pekanbaru",
        "batam",
        "padang",
        "lampung",
        "polda metro",
        "polda jabar",
        "polda jatim",
        "polda jateng",
        "mutasi jabatan",
        "polres metro",
        "satlantas",
        "reskrim",
        "densus 88",
        "provost",
        "kombes pol",
        "brigjen pol",
        "irjen pol",
        "jenderal polri",
        "humas polda",
        "kapolresta",
        "korlantas",
        "brimob",
        "baharkam",
        "bareskrim",
        "wakapolda",
        "kapolda",
        "kapolres",
        "kapolsek",
        "mutasi polri",
        "kapolri",
        "divhumas polri",
        "sabhara",
        "binmas",
        "polairud",
        "baintelkam",
        "propam",
        "paminal",
        "lantas",
        "siber polri",
        "narkoba polri",
        "polisi presisi",
        "tni polri",
        "patroli malam",
        "razia lalu lintas",
        "unjuk rasa",
        "aksi demo",
        "buruh demo",
        "mahasiswa aksi",
        "mogok kerja",
        "kawalan polisi",
        "pengamanan demo",
        "kapolda metro",
        "tribratanews",
        "divisi humas",
        "kpk ri",
        "kejagung",
        "pn jakarta",
        "mk ri",
        "dpr ri",
        "presiden ri",
        "menteri ri",
        "pilkada",
        "pemilu",
        "koalisi",
        "politik indonesia",
        "partai politik",
        "anggaran polda",
        "dana hibah",
        "korupsi polri",
        "pungli jalanan",
        "penegakan hukum",
        "keamanan ketertiban",
        "kamtibmas",
        "polres kabupaten",
    ];

    let saham_kws = vec![
        "bbca",
        "bbri",
        "bmri",
        "bbni",
        "asii",
        "tlkm",
        "goto",
        "amrt",
        "byan",
        "bumi",
        "adro",
        "ptba",
        "pgas",
        "antm",
        "inco",
        "hrum",
        "itmg",
        "unvr",
        "icbp",
        "indf",
        "klbf",
        "myor",
        "smgr",
        "intp",
        "excl",
        "isat",
        "towr",
        "tbig",
        "brpt",
        "tpia",
        "ades",
        "akra",
        "brms",
        "bull",
        "boga",
        "cpin",
        "ctra",
        "eraa",
        "hmsp",
        "indy",
        "jpfa",
        "jsmr",
        "mdka",
        "medc",
        "scma",
        "smra",
        "untr",
        "wood",
        "ihsg",
        "saham syariah",
        "dividend yield",
        "reksadana",
        "obligasi",
        "inflasi",
        "suku bunga bi",
        "market cap",
        "stock split",
        "buyback saham",
        "foreign flow",
        "net buy",
        "net sell",
        "valuasi saham",
        "pbv",
        "per",
        "der",
        "roe",
        "analisis teknikal",
        "analisis fundamental",
        "rekomendasi saham",
        "saham bluechip",
        "saham gorengan",
        "ipo baru",
        "prospektus",
        "laporan keuangan",
        "laba bersih",
        "pendapatan emiten",
        "rups",
        "dividen tunai",
        "cum date",
        "ex date",
        "saham tambang",
        "saham bank",
        "saham properti",
        "saham teknologi",
        "saham konsumen",
        "saham energi",
        "saham infrastruktur",
        "saham otomotif",
        "investor ritel",
        "bandarmologi",
        "sekuritas",
        "rekening dana",
        "broker summary",
        "suspensi saham",
        "delisting",
        "right issue",
        "waran",
        "saham marjin",
        "cut loss",
        "take profit",
    ];

    let geopolitics_kws = vec![
        "us china relations",
        "nato summit",
        "middle east conflict",
        "ukraine war",
        "russia sanctions",
        "south china sea",
        "taiwan strait",
        "israel hamas",
        "north korea nuclear",
        "iran nuclear deal",
        "un security council",
        "g20 summit",
        "brics expansion",
        "asean summit",
        "european union defence",
        "semiconductor war",
        "trade tariffs",
        "sovereignty dispute",
        "military alliance",
        "proxy war",
        "cyber warfare",
        "energy security",
        "nuclear deterrence",
        "border conflict",
        "maritime border",
        "oil embargo",
        "grain corridor",
        "defense budget",
        "arms race",
        "intelligence agency",
        "red sea attack",
        "suez canal shipping",
        "strait of malacca",
        "strait of hormuz",
        "cyber espionage",
        "missile defense",
        "space force",
        "hypersonic weapon",
        "foreign aid policy",
        "diplomatic relations",
        "peace treaty",
        "bilateral talks",
        "sanctions list",
        "territorial waters",
        "exclusive economic zone",
        "military drills",
        "joint exercise",
        "naval deployment",
        "airspace violation",
        "geopolitical risk",
        "global supply chain",
        "rare earths monopoly",
        "arctic sovereignty",
        "climate diplomacy",
        "refugee crisis",
        "border security",
        "political asylum",
        "g7 summit",
        "nuclear non proliferation",
        "chemical weapons",
        "biological defense",
        "arms sales",
        "drone warfare",
        "mercenary group",
        "insurgency",
        "civil war",
        "coup detat",
        "regime change",
        "propaganda war",
        "hybrid warfare",
        "critical infrastructure",
        "satellites defense",
        "coalition forces",
        "peacekeeping mission",
        "refugee camp",
        "humanitarian aid",
        "geopolitical strategy",
        "foreign policy expert",
        "think tank global",
        "intelligence brief",
        "military coup",
        "strategic partnership",
        "national security strategy",
        "disinformation campaign",
        "cyber attack government",
        "border fence",
        "visa restrictions",
        "diplomatic immunity",
        "embassy security",
        "consulate warning",
    ];

    let tech_kws = vec![
        "rust programming",
        "webassembly",
        "kubernetes",
        "docker container",
        "microservices architecture",
        "linux kernel",
        "serverless computing",
        "cybersecurity",
        "zero trust security",
        "cryptography",
        "cloud computing",
        "aws cloud",
        "azure cloud",
        "google cloud platform",
        "android 15",
        "ios 18",
        "macbook pro M4",
        "rtx 5090",
        "intel core ultra",
        "amd ryzen",
        "quantum computing",
        "blockchain technology",
        "internet of things",
        "edge computing",
        "smart home iot",
        "5g network",
        "6g technology",
        "starlink satellite",
        "software engineering",
        "functional programming",
        "object oriented programming",
        "compiler design",
        "database management",
        "postgresql",
        "mongodb",
        "redis cache",
        "graphql api",
        "restful api",
        "grpc protocol",
        "typescript language",
        "javascript runtime",
        "nodejs",
        "deno runtime",
        "bun runtime",
        "react framework",
        "nextjs",
        "vuejs",
        "svelte framework",
        "flutter dev",
        "react native",
        "swiftui",
        "kotlin multiplatform",
        "ci cd pipeline",
        "github actions",
        "gitlab ci",
        "terraform iac",
        "ansible automation",
        "prometheus monitoring",
        "grafana dashboard",
        "elk stack",
        "api gateway",
        "message queue",
        "apache kafka",
        "rabbitmq",
        "web sockets",
        "http3 protocol",
        "dns security",
        "ssl tls certificate",
        "reverse proxy",
        "load balancer",
        "system design",
        "software architecture",
        "refactoring code",
        "clean code",
        "test driven development",
        "unit testing",
        "integration testing",
        "profiling performance",
        "memory leak debugging",
        "garbage collection",
        "concurrency models",
        "async programming",
        "multithreading",
        "compiler optimization",
        "open source project",
        "git version control",
        "dependency injection",
        "package manager",
        "web scraping",
        "data pipeline",
    ];

    let ai_kws = vec![
        "large language models",
        "gpt-4o",
        "claude 3.5 sonnet",
        "gemini 1.5 pro",
        "llama 3",
        "generative ai",
        "neural networks",
        "machine learning",
        "deep learning",
        "computer vision",
        "natural language processing",
        "agentic ai",
        "ai safety",
        "ai alignment",
        "ai chip",
        "nvidia h100",
        "tpu v5",
        "groq lpu",
        "reinforcement learning",
        "prompt engineering",
        "retrieval augmented generation",
        "fine tuning llm",
        "ai copyright",
        "ai regulations",
        "artificial general intelligence",
        "openai search",
        "anthropic research",
        "google deepmind",
        "meta ai",
        "mistral ai",
        "hugging face",
        "vector database",
        "milvus",
        "qdrant",
        "pinecone",
        "chromadb",
        "llmops",
        "transformer architecture",
        "attention mechanism",
        "diffusion models",
        "midjourney v6",
        "stable diffusion",
        "sora openai",
        "ai coding assistant",
        "github copilot",
        "cursor editor",
        "superalignment",
        "ai ethics",
        "explainable ai",
        "bias in ai",
        "data labeling",
        "reinforcement learning rlhf",
        "dpo alignment",
        "mixture of experts",
        "quantization llm",
        "retrieval models",
        "semantic search",
        "embeddings opena",
        "multimodal ai",
        "speech to text",
        "text to speech",
        "autonomous agents",
        "auto-gpt",
        "babyagi",
        "langchain framework",
        "llamaindex",
        "autogen microsoft",
        "crewai",
        "semantic kernel",
        "pytorch",
        "tensorflow",
        "jax google",
        "ai model evaluation",
        "perplexity ai",
        "conversational ai",
        "voice assistant",
        "robotic process automation",
        "neuromorphic computing",
        "ai accelerator",
        "tpu pod",
        "edge ai",
        "federated learning",
        "active learning",
        "transfer learning",
        "few shot learning",
        "zero shot learning",
        "knowledge distillation",
        "adversarial attacks ai",
        "deepfake detection",
        "synthetic data",
    ];

    let environment_kws_id = vec![
        "perubahan iklim",
        "pemanasan global",
        "emisi karbon",
        "energi terbarukan",
        "energi hijau",
        "tenaga surya",
        "tenaga angin",
        "keberlanjutan",
        "keanekaragaman hayati",
        "deforestasi",
        "polusi laut",
        "sampah plastik",
        "kendaraan listrik",
        "jejak karbon",
        "nol emisi",
        "gas rumah kaca",
        "perjanjian paris",
        "kebijakan lingkungan",
        "konservasi",
        "perlindungan satwa",
        "pertanian berkelanjutan",
        "ramah lingkungan",
        "energi bersih",
        "aksi iklim",
        "bahan bakar fosil",
        "pltu batubara",
        "krisis iklim",
        "aktivis lingkungan",
        "greenwashing",
        "penangkapan karbon",
        "energi hidrogen",
        "panas bumi",
        "pembangunan berkelanjutan",
        "ekonomi sirkular",
        "konservasi air",
        "kekeringan",
        "banjir iklim",
        "cuaca ekstrem",
        "kenaikan muka air laut",
        "pencairan gletser",
        "kerusakan terumbu karang",
        "spesies terancam punah",
        "hilangnya habitat",
        "reboisasi",
        "penghijauan",
        "perikanan berkelanjutan",
        "mikroplastik",
        "polusi udara",
        "kualitas udara jakarta",
        "karhutla",
        "pajak karbon",
        "pembiayaan iklim",
        "obligasi hijau",
        "kepunahan spesies",
        "kerusakan ekologi",
        "pengasaman laut",
        "penangkapan ikan berlebih",
        "pembalakan liar",
        "degradasi tanah",
        "pencairan permafrost",
        "penghijauan kota",
        "bebas sampah",
        "veganisme iklim",
        "keadilan iklim",
        "pengungsi iklim",
        "teknologi hijau",
        "panel surya",
        "turbin angin",
        "energi pasang surut",
        "energi biomassa",
        "penyimpanan energi",
        "teknologi baterai",
        "jaringan pintar",
        "efisiensi energi",
        "bangunan hijau",
        "sertifikasi leed",
        "transportasi umum iklim",
        "infrastruktur sepeda",
        "limbah makanan",
        "diet nabati",
        "pertanian regeneratif",
        "wanatani",
        "permakultur",
        "pengomposan",
        "pencemaran air",
        "limbah beracun",
        "bahan berbahaya",
        "tumpahan minyak",
        "fracking",
        "dampak lingkungan tambang",
    ];

    let environment_kws_en = vec![
        "climate change",
        "global warming",
        "carbon emissions",
        "renewable energy",
        "green energy",
        "solar power",
        "wind energy",
        "sustainability",
        "biodiversity",
        "deforestation",
        "ocean pollution",
        "plastic waste",
        "electric vehicles",
        "carbon footprint",
        "net zero emissions",
        "greenhouse gases",
        "paris agreement",
        "cop28",
        "climate summit",
        "environmental policy",
        "conservation",
        "wildlife protection",
        "sustainable agriculture",
        "eco-friendly",
        "clean energy",
        "climate action",
        "fossil fuels",
        "coal power",
        "climate crisis",
        "environmental activism",
        "greenwashing",
        "carbon capture",
        "hydrogen energy",
        "geothermal energy",
        "sustainable development",
        "circular economy",
        "water conservation",
        "drought",
        "floods climate",
        "extreme weather",
        "sea level rise",
        "melting glaciers",
        "coral reef bleaching",
        "endangered species",
        "habitat loss",
        "reforestation",
        "afforestation",
        "sustainable fishing",
        "microplastics",
        "air pollution",
        "carbon pricing",
        "climate finance",
        "green bonds",
        "biodiversity loss",
        "ecological collapse",
        "ocean acidification",
        "overfishing",
        "illegal logging",
        "soil degradation",
        "permafrost melting",
        "urban greening",
        "zero waste",
        "veganism climate",
        "climate justice",
        "climate refugees",
        "green tech",
        "solar panels",
        "wind turbines",
        "tidal energy",
        "biomass energy",
        "energy storage",
        "battery technology",
        "smart grid",
        "energy efficiency",
        "green building",
        "leed certification",
        "public transit climate",
        "cycling infrastructure",
        "food waste",
        "plant-based diet",
        "regenerative agriculture",
        "agroforestry",
        "permaculture",
        "composting",
        "water pollution",
        "toxic waste",
        "hazardous materials",
        "oil spill",
        "fracking",
        "mining environmental impact",
    ];

    let environment_direct = vec![
        (
            "The Guardian Environment",
            "https://www.theguardian.com/environment/rss",
        ),
        (
            "Science Daily Climate",
            "https://www.sciencedaily.com/rss/earth_climate/climate.xml",
        ),
        (
            "Science Daily Environment",
            "https://www.sciencedaily.com/rss/earth_climate/environmental_issues.xml",
        ),
        (
            "Science News Environment",
            "https://www.sciencenews.org/topic/environment/feed",
        ),
        (
            "Phys.org Earth News",
            "https://phys.org/rss-feed/earth-news/",
        ),
        (
            "Phys.org Environment",
            "https://phys.org/rss-feed/earth-news/environment/",
        ),
        (
            "UN News Climate",
            "https://news.un.org/feed/subscribe/en/news/topic/climate-change/feed/rss.xml",
        ),
        (
            "Earth Observatory",
            "https://earthobservatory.nasa.gov/feeds/earth-observatory.rss",
        ),
        ("Grist", "https://grist.org/feed/"),
        ("EcoWatch", "https://www.ecowatch.com/feed"),
        (
            "Republika Nasional",
            "https://www.republika.co.id/rss/nasional",
        ),
        ("Tempo Nasional", "https://rss.tempo.co/nasional"),
        (
            "CNN Indonesia Nasional",
            "https://www.cnnindonesia.com/nasional/rss",
        ),
        ("VOA Indonesia", "https://www.voaindonesia.com/api/z_y_q"),
        (
            "Renewable Energy World",
            "https://www.renewableenergyworld.com/feed/",
        ),
    ];

    let sports_id_kws = vec![
        "timnas indonesia", "liga 1 indonesia", "persib bandung", "persija jakarta", "persebaya surabaya",
        "arema fc", "bali united", "psm makassar", "pssi", "badminton indonesia",
        "pbsi", "jonatan christie", "anthony sinisuka ginting", "gregoria mariska", "fajar alfian",
        "muhammad rian ardianto", "apriyani rahayu", "kevin sanjaya", "marcus fernaldi gideon", "hendra setiawan",
        "mohammad ahsan", "piala aff", "sea games indonesia", "asean para games", "indonesia open",
        "indonesia masters", "ibl indonesia", "satria muda", "pelita jaya", "prawira bandung",
        "proliga", "lavani", "bhayangkara presisi", "jakarta bin", "bandung bjb tandamata",
        "motogp mandalika", "mandalika racing", "mario aji", "sean gelael", "rio haryanto",
        "pon", "pekan olahraga nasional", "kemenpora", "dito ariotedjo", "shin tae yong",
        "pratama arhan", "asnawi mangkualam", "marselino ferdinan", "witan sulaeman", "egy maulana vikri",
        "rizky ridho", "ernando ari", "ricky kambuaya", "saddil ramdani", "yakob sayuri",
        "yance sayuri", "ramadhan sananta", "dimas drajad", "hugo samir", "indonesia u-23",
        "indonesia u-20", "indonesia u-17", "bima sakti", "indra sjafri", "erick thohir pssi",
        "liga 2 indonesia", "sriwijaya fc", "persipura", "psms medan", "semen padang fc",
        "persiraja", "persela", "gresik united", "deltras sidoarjo", "psim yogyakarta",
        "pss sleman", "persis solo", "ps blitar", "persiba balikpapan", "barito putera",
        "borneo fc", "rans nusantara", "dewa united", "persik kediri", "persikabo",
        "persita tangerang", "madura united", "bhayangkara fc", "pscs cilacap", "persijap jepara",
        "psipa pati", "pshw", "sulut united", "kalteng putra"
    ];
    let sports_global_kws = vec![
        "premier league", "champions league", "la liga", "serie a", "bundesliga",
        "ligue 1", "fifa world cup", "uefa euro", "copa america", "afcon",
        "lionel messi", "cristiano ronaldo", "kylian mbappe", "erling haaland", "jude bellingham",
        "vinicius junior", "pep guardiola", "carlo ancelotti", "jurgen klopp", "arsenal fc",
        "manchester city", "manchester united", "liverpool fc", "chelsea fc", "tottenham hotspur",
        "real madrid", "fc barcelona", "atletico madrid", "bayern munich", "borussia dortmund",
        "juventus", "ac milan", "inter milan", "paris saint germain", "nba",
        "lebron james", "stephen curry", "kevin durant", "nikola jokic", "giannis antetokounmpo",
        "luka doncic", "boston celtics", "los angeles lakers", "golden state warriors", "miami heat",
        "nfl", "super bowl", "patrick mahomes", "tom brady", "kansas city chiefs",
        "san francisco 49ers", "dallas cowboys", "mlb", "world series", "shohei ohtani",
        "new york yankees", "los angeles dodgers", "nhl", "stanley cup", "connor mcdavid",
        "toronto maple leafs", "vegas golden knights", "formula 1", "max verstappen", "lewis hamilton",
        "charles leclerc", "lando norris", "red bull racing", "mercedes amg f1", "scuderia ferrari",
        "mclaren f1", "aston martin f1", "motogp", "francesco bagnaia", "marc marquez",
        "fabio quartararo", "jorge martin", "tennis atp", "tennis wta", "novak djokovic",
        "carlos alcaraz", "jannik sinner", "iga swiatek", "aryna sabalenka", "coco gauff",
        "wimbledon", "us open tennis", "roland garros", "australian open", "golf pga",
        "scottie scheffler", "rory mcilroy", "tiger woods", "the masters golf", "olympic games",
        "ufc", "conor mcgregor", "jon jones", "islam makhachev", "wwe",
        "roman reigns", "cody rhodes"
    ];

    let categories_kws = vec![
        ("Indonesia", "id", indonesia_kws),
        ("Finance", "en", saham_kws),
        ("Geopolitics", "en", geopolitics_kws),
        ("Tech", "en", tech_kws),
        ("AI", "en", ai_kws),
        ("Sports", "id", sports_id_kws),
        ("Sports", "en", sports_global_kws),
        ("Environment", "id", environment_kws_id),
        ("Environment", "en", environment_kws_en),
    ];

    for (cat, lang, kws) in categories_kws {
        for kw in kws {
            let encoded = url_encode(kw);
            let url_str = if lang == "id" {
                format!("https://news.google.com/rss/search?q={}&hl=id&gl=ID&ceid=ID:id", encoded)
            } else {
                format!(
                    "https://news.google.com/rss/search?q={}&hl=en-US&gl=US&ceid=US:en",
                    encoded
                )
            };
            let source_name_str = format!("Google News - {}", kw);
            
            sources.push(FeedSource {
                url: Box::leak(url_str.into_boxed_str()),
                category: cat,
                source_name: Box::leak(source_name_str.into_boxed_str()),
            });
        }
    }

    for (name, url) in environment_direct {
        sources.push(FeedSource {
            url,
            category: "Environment",
            source_name: name,
        });
    }

    sources
}

fn url_encode(s: &str) -> String {
    let mut encoded = String::new();
    for b in s.as_bytes() {
        match *b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*b as char);
            }
            b' ' => {
                encoded.push('+');
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", b));
            }
        }
    }
    encoded
}

pub fn get_categories() -> Vec<&'static str> {
    let mut cats = vec![
        "All",
        "Indonesia",
        "World",
        "Finance",
        "Tech",
        "AI",
        "Crypto",
        "Science",
        "Health",
        "Lifestyle",
        "Sports",
        "Entertainment",
        "Gaming",
        "Auto",
        "Legal",
        "Security",
        "Geopolitics",
        "Environment",
    ];
    cats.sort();
    cats.dedup();
    cats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_sources_not_empty() {
        let sources = get_sources();
        assert!(!sources.is_empty(), "Sources list should not be empty");
    }

    #[test]
    fn test_get_categories_not_empty() {
        let categories = get_categories();
        assert!(
            !categories.is_empty(),
            "Categories list should not be empty"
        );
    }

    #[test]
    fn test_sources_categories_consistency() {
        let sources = get_sources();
        let categories = get_categories();
        for source in sources {
            assert!(
                categories.contains(&source.category),
                "Category '{}' of source '{}' not found in categories list",
                source.category,
                source.source_name
            );
        }
    }

    #[test]
    fn test_sources_url_validity() {
        let sources = get_sources();
        for source in sources {
            assert!(
                source.url.starts_with("http"),
                "URL '{}' of source '{}' is invalid",
                source.url,
                source.source_name
            );
        }
    }
}
