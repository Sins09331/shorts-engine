use crate::model::{Aspect, Clip, Feed, Settings, Stats, Stream, StreamKind};

const DEMO_MP4: &str = "https://test-videos.co.uk/vids";
const BLENDER: &str = "https://download.blender.org/durian/trailer";
const MDN: &str = "https://mdn.github.io/shared-assets/videos";
const MDN_LEGACY: &str = "https://interactive-examples.mdn.mozilla.net/media/cc0-videos";
const MUX_HLS: &str = "https://test-streams.mux.dev";
const APPLE_HLS: &str =
    "https://devstreaming-cdn.apple.com/videos/streaming/examples/img_bipbop_adv_example_fmp4/master.m3u8";

fn mp4(url: String) -> Vec<Stream> {
    vec![Stream {
        label: "auto".into(),
        kind: StreamKind::Mp4,
        url,
    }]
}

fn vertical(key: &str) -> String {
    format!("https://picsum.photos/seed/{key}/720/1280")
}

fn landscape(key: &str) -> String {
    format!("https://picsum.photos/seed/{key}/1280/720")
}

#[derive(Default)]
struct Draft<'a> {
    id: &'a str,
    title: &'a str,
    channel: &'a str,
    duration_secs: u32,
    poster: String,
    streams: Vec<Stream>,
    views: u64,
    likes: u64,
    comments: u64,
}

impl<'a> Draft<'a> {
    fn short(self) -> Clip {
        self.build(Aspect::Vertical)
    }

    fn video(self) -> Clip {
        self.build(Aspect::Landscape)
    }

    fn build(self, aspect: Aspect) -> Clip {
        Clip {
            id: self.id.to_string(),
            title: self.title.to_string(),
            channel: self.channel.to_string(),
            aspect,
            duration_secs: self.duration_secs,
            poster: self.poster,
            streams: self.streams,
            stats: Stats {
                views: self.views,
                likes: self.likes,
                comments: self.comments,
            },
        }
    }
}

pub fn demo_feed() -> Feed {
    let shorts = vec![
        Draft {
            id: "s-jellyfish",
            title: "Ubur-ubur neon di akuarium gelap",
            channel: "@aquariumid",
            duration_secs: 10,
            poster: vertical("jellyfish-neon"),
            streams: mp4(format!("{DEMO_MP4}/jellyfish/mp4/h264/720/Jellyfish_720_10s_1MB.mp4")),
            views: 1_284_000,
            likes: 92_400,
            comments: 1_204,
        }
        .short(),
        Draft {
            id: "s-flower",
            title: "Timelapse bunga mekar, 24 detik",
            channel: "@timelapse.id",
            duration_secs: 24,
            poster: vertical("bloom-timelapse"),
            streams: mp4(format!("{MDN}/flower.mp4")),
            views: 842_100,
            likes: 51_300,
            comments: 642,
        }
        .short(),
        Draft {
            id: "s-friday",
            title: "Klip pendek yang bikin ulang terus",
            channel: "@komediadmin",
            duration_secs: 30,
            poster: vertical("friday-loop"),
            streams: mp4(format!("{MDN_LEGACY}/friday.mp4")),
            views: 3_902_000,
            likes: 410_800,
            comments: 8_921,
        }
        .short(),
        Draft {
            id: "s-bunny",
            title: "Kelinci gede vs tiga pengganggu",
            channel: "@animasipendek",
            duration_secs: 10,
            poster: vertical("bunny-short"),
            streams: mp4(format!(
                "{DEMO_MP4}/bigbuckbunny/mp4/h264/720/Big_Buck_Bunny_720_10s_1MB.mp4"
            )),
            views: 512_300,
            likes: 24_100,
            comments: 318,
        }
        .short(),
        Draft {
            id: "s-sintel",
            title: "Trailer Sintel — 52 detik sinematik",
            channel: "@blenderid",
            duration_secs: 52,
            poster: vertical("sintel-vertical"),
            streams: mp4(format!("{BLENDER}/sintel_trailer-480p.mp4")),
            views: 2_140_000,
            likes: 178_900,
            comments: 3_102,
        }
        .short(),
        Draft {
            id: "s-hls",
            title: "Uji stream HLS langsung (adaptive bitrate)",
            channel: "@engine",
            duration_secs: 30,
            poster: vertical("hls-test"),
            streams: vec![Stream {
                label: "auto (HLS)".into(),
                kind: StreamKind::Hls,
                url: format!("{MUX_HLS}/test_001/stream.m3u8"),
            }],
            views: 674_500,
            likes: 38_200,
            comments: 902,
        }
        .short(),
    ];

    let home = vec![
        Draft {
            id: "h-sintel-720",
            title: "Sintel — trailer resmi 720p",
            channel: "Blender Foundation",
            duration_secs: 52,
            poster: landscape("sintel-trailer"),
            streams: mp4(format!("{BLENDER}/sintel_trailer-720p.mp4")),
            views: 12_400_000,
            likes: 980_000,
            comments: 24_100,
        }
        .video(),
        Draft {
            id: "h-bipbop",
            title: "Stream HLS Apple (fMP4, multi-bitrate)",
            channel: "Apple Dev Streams",
            duration_secs: 600,
            poster: landscape("hls-bipbop"),
            streams: vec![Stream {
                label: "auto (HLS)".into(),
                kind: StreamKind::Hls,
                url: APPLE_HLS.into(),
            }],
            views: 5_120_000,
            likes: 322_000,
            comments: 8_400,
        }
        .video(),
        Draft {
            id: "h-mux",
            title: "HLS Mux: uji playback adaptif",
            channel: "Mux Test Streams",
            duration_secs: 600,
            poster: landscape("hls-mux"),
            streams: vec![Stream {
                label: "auto (HLS)".into(),
                kind: StreamKind::Hls,
                url: format!("{MUX_HLS}/x36xhzz/x36xhzz.m3u8"),
            }],
            views: 8_940_000,
            likes: 702_000,
            comments: 15_800,
        }
        .video(),
        Draft {
            id: "h-sintel-1080",
            title: "Sintel — trailer 1080p (bitrate tinggi)",
            channel: "Blender Foundation",
            duration_secs: 52,
            poster: landscape("sintel-1080"),
            streams: mp4(format!("{BLENDER}/sintel_trailer-1080p.mp4")),
            views: 3_220_000,
            likes: 210_000,
            comments: 5_200,
        }
        .video(),
        Draft {
            id: "h-jellyfish",
            title: "Jellyfish 720p — uji warna dan gerak",
            channel: "@aquariumid",
            duration_secs: 10,
            poster: landscape("jellyfish-wide"),
            streams: mp4(format!(
                "{DEMO_MP4}/jellyfish/mp4/h264/720/Jellyfish_720_10s_1MB.mp4"
            )),
            views: 1_860_000,
            likes: 96_000,
            comments: 2_100,
        }
        .video(),
        Draft {
            id: "h-flower",
            title: "Bunga mekar — klip CC0 pendek",
            channel: "MDN Shared Assets",
            duration_secs: 24,
            poster: landscape("flower-wide"),
            streams: mp4(format!("{MDN}/flower.mp4")),
            views: 948_000,
            likes: 61_400,
            comments: 1_640,
        }
        .video(),
    ];

    Feed { shorts, home }
}

pub fn default_settings() -> Settings {
    Settings {
        app_name: "Shorts Engine".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        autoplay: true,
        muted_by_default: true,
        resume: true,
        engine: "rust + webview".into(),
    }
}
