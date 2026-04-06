pub static QUOTES: &[&str] = &[
    // On learning & knowledge
    "The only true wisdom is in knowing you know nothing. — Socrates",
    "An investment in knowledge pays the best interest. — Benjamin Franklin",
    "The more I learn, the more I realize how much I don't know. — Einstein",
    "Education is not the filling of a pail, but the lighting of a fire. — W.B. Yeats",
    "The mind is not a vessel to be filled but a fire to be kindled. — Plutarch",
    "To know that you do not know is the beginning of knowing. — Confucius",
    "Wonder is the beginning of wisdom. — Socrates",
    "The wisest mind has something yet to learn. — George Santayana",
    "All men by nature desire knowledge. — Aristotle",
    "Knowing yourself is the beginning of all wisdom. — Aristotle",
    "The unexamined life is not worth living. — Socrates",
    "Real knowledge is to know the extent of one's ignorance. — Confucius",
    "Learning never exhausts the mind. — Leonardo da Vinci",
    "A mind that is stretched by a new experience can never go back to its old dimensions. — Oliver Wendell Holmes",
    "Knowledge is power. — Francis Bacon",
    // On focus & discipline
    "First say to yourself what you would be; and then do what you have to do. — Epictetus",
    "It is not enough to have a good mind; the main thing is to use it well. — Descartes",
    "Concentration is the root of all the higher abilities in man. — Bruce Lee",
    "What we plant in the soil of contemplation, we shall reap in the harvest of action. — Meister Eckhart",
    "To do two things at once is to do neither. — Publilius Syrus",
    "The secret of getting ahead is getting started. — Mark Twain",
    // On effort & growth
    "We are what we repeatedly do. Excellence, then, is not an act but a habit. — Aristotle",
    "He who has a why to live can bear almost any how. — Nietzsche",
    "That which does not kill us makes us stronger. — Nietzsche",
    "The impediment to action advances action. What stands in the way becomes the way. — Marcus Aurelius",
    "The obstacle is the path. — Zen proverb",
    "Do not go where the path may lead; go where there is no path and leave a trail. — Emerson",
    "It always seems impossible until it's done. — Nelson Mandela",
    "Great works are performed not by strength but by perseverance. — Samuel Johnson",
    "What is to give light must endure burning. — Viktor Frankl",
    // On time & attention
    "The present moment is the only moment available to us, and it is the door to all moments. — Thich Nhat Hanh",
    "Confine yourself to the present. — Marcus Aurelius",
    "Time is the most valuable thing a man can spend. — Theophrastus",
    "Lost time is never found again. — Benjamin Franklin",
    "You may delay, but time will not. — Benjamin Franklin",
    "Dost thou love life? Then do not squander time. — Benjamin Franklin",
    "How we spend our days is, of course, how we spend our lives. — Annie Dillard",
    // On depth & mastery
    "An expert is a person who has made all the mistakes that can be made in a very narrow field. — Niels Bohr",
    "The more you know, the more you know you don't know. — Aristotle",
    "Practice is the best of all instructors. — Publilius Syrus",
    "A little learning is a dangerous thing; drink deep, or taste not the Pierian spring. — Alexander Pope",
    "You cannot teach a man anything; you can only help him discover it in himself. — Galileo",
    "The roots of education are bitter, but the fruit is sweet. — Aristotle",
];

/// Pick a quote by index, cycling through the full list.
pub fn pick(idx: usize) -> &'static str {
    QUOTES[idx % QUOTES.len()]
}
