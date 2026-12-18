//! Optional per-consumer cursors. The complete replay state is (seed, position).

macro_rules! stream {
    ($name:ident, $word:ty, $float:ty, $next:ident, $sample:ident,
     $noise:ident, $draw:ident, $skip:ident, $fill:ident, $unit:ident) => {
        pub struct $name {
            seed: $word,
            position: $word,
        }

        impl $name {
            /// Start at position zero. Every seed is valid.
            pub fn new(seed: $word) -> Self {
                Self { seed, position: 0 }
            }

            pub fn seed(&self) -> $word {
                self.seed
            }

            /// Index of the word the next draw will read.
            pub fn position(&self) -> $word {
                self.position
            }

            /// Read an absolute position without moving the cursor.
            pub fn at(&self, position: $word) -> $word {
                crate::$noise(position, self.seed)
            }

            pub fn seek(&mut self, position: $word) {
                self.position = position;
            }

            /// Skip count words in constant time, wrapping the position.
            pub fn skip(&mut self, count: $word) {
                crate::$skip(&mut self.position, count);
            }

            pub fn $next(&mut self) -> $word {
                crate::$draw(&mut self.position, self.seed)
            }

            /// Consume exactly one word and return a value in [0, 1).
            pub fn $sample(&mut self) -> $float {
                crate::$unit(self.$next())
            }

            /// Consume one word per slot. An empty destination changes nothing.
            pub fn fill(&mut self, out: &mut [$word]) {
                crate::$fill(self.position, self.seed, out);
                self.skip(out.len() as $word);
            }
        }
    };
}

stream!(
    Rng32, u32, f32, next_u32, next_f32, noise32, draw32, skip32, fill32, unit_f32
);
stream!(
    Rng64, u64, f64, next_u64, next_f64, noise64, draw64, skip64, fill64, unit_f64
);
