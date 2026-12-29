use crate::{ir::*, state::*};

// @count FinalChapterNr final_chapter_nr none
pub fn final_chapter_nr(g: &G, it: &It, _a: u16) -> i32 {
    g.fc(it.src).saga as i32
}
