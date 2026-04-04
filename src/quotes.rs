pub static QUOTES: &[&str] = &[
    "You have power over your mind, not outside events. Realize this, and you will find strength.",
    "Waste no more time arguing about what a good man should be. Be one.",
    "The impediment to action advances action. What stands in the way becomes the way.",
    "Confine yourself to the present.",
    "Very little is needed to make a happy life; it is all within yourself, in your way of thinking.",
    "Do what nature requires. Get moving right away, if possible; don't look around to see if people will know about it.",
    "Accept the things to which fate binds you.",
    "It is not death that a man should fear, but he should fear never beginning to live.",
    "Dwell on the beauty of life. Watch the stars, and see yourself running with them.",
    "When you wake up in the morning, tell yourself: the people I deal with today will be meddling, ungrateful, arrogant.",
    "If someone is able to show me that what I think or do is not right, I will happily change.",
    "The best revenge is to be unlike him who performed the injury.",
    "Never let the future disturb you. You will meet it, if you have to, with the same weapons of reason which today arm you against the present.",
];

/// Pick a pseudo-random quote based on a seed (use session count or elapsed secs).
pub fn pick(seed: usize) -> &'static str {
    QUOTES[seed % QUOTES.len()]
}
