//! What the computer plays, as words, when the head wants to hear it.

use crate::body::Sound;
use crate::ears::Reader;
use compio::time::sleep;
use futures_channel::mpsc::unbounded;
use futures_util::{StreamExt, future::{Either, select}};
use std::{pin::pin, time::{Duration, Instant}};

const RATE: usize = 16_000;
/// The user's own words wait while a piece is read, so it is short.
const PIECE: usize = 15 * RATE;
const BLOCK: usize = RATE / 10;
/// About -60 dB: quieter is nothing that a person would hear.
const LOUD: f32 = 0.001;

fn power(pcm: &[f32]) -> f32 { pcm.iter().map(|x| x * x).sum::<f32>() / pcm.len().max(1) as f32 }

/// Where to cut so that no word is split: the quietest tenth of a second of the last four.
fn cut(pcm: &[f32]) -> usize {
    let from = pcm.len() - 4 * RATE;
    let quietest = pcm[from..].chunks_exact(BLOCK).enumerate().min_by(|a, b| power(a.1).total_cmp(&power(b.1))).map_or(0, |(i, _)| i);
    from + quietest * BLOCK + BLOCK / 2
}

/// Listens until it has been quiet for 3 s after some sound, at most `limit`. The words are ready soon after that.
pub async fn hear(reader: Reader, limit: Duration) -> Result<String, String> {
    let start = Instant::now();
    let (tx, mut rx) = unbounded();
    let sound = Sound::open(move |pcm| { let _ = tx.unbounded_send(pcm.to_vec()); })?;
    let (mut pcm, mut answers, mut loud) = (Vec::new(), Vec::new(), None::<Instant>);
    while start.elapsed() < limit && loud.is_none_or(|at| at.elapsed() < Duration::from_secs(3)) {
        // A system may send nothing at all while nothing plays.
        let Either::Left((piece, _)) = select(rx.next(), pin!(sleep(Duration::from_millis(200)))).await else { continue };
        let Some(piece) = piece else { break };
        if power(&piece) > LOUD * LOUD { loud = Some(Instant::now()) }
        // Silence before the first sound says nothing.
        if loud.is_some() { pcm.extend(piece) }
        if pcm.len() >= PIECE {
            let rest = pcm.split_off(cut(&pcm));
            answers.push(reader.read(std::mem::replace(&mut pcm, rest)));
        }
    }
    drop(sound);
    let seconds = start.elapsed().as_secs();
    if loud.is_none() { return Ok(format!("You listened to the computer for {seconds} s: it played nothing.")) }
    if pcm.len() > RATE / 2 { answers.push(reader.read(pcm)) }
    let mut words = Vec::new();
    for answer in answers {
        let text = answer.await.map_err(|_| "the speech model stopped")??;
        if !text.is_empty() { words.push(text) }
    }
    if words.is_empty() { return Ok(format!("You listened to the computer for {seconds} s: it played sound without words.")) }
    Ok(format!("You listened to the computer for {seconds} s and heard: {}", serde_json::json!(words.join(" "))))
}

#[test]
fn a_piece_ends_in_a_pause() {
    let mut pcm: Vec<f32> = (0..PIECE).map(|i| (i as f32 * 0.3).sin() * 0.2).collect();
    pcm[13 * RATE..13 * RATE + 2 * BLOCK].fill(0.0);
    let at = cut(&pcm);
    assert!((13 * RATE..13 * RATE + 2 * BLOCK).contains(&at), "{at}");
}
