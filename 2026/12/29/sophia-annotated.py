#!/usr/bin/env python3

# $Source: /home/x/Dropbox/2/src/blog/2026/12/29/RCS/sophia-annotated.py,v $
# $Date: 2026/12/30 07:12:19 $
# $Revision: 1.1 $

# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy", "soundfile>=0.13", "mido"]
# ///
"""Für Sophia — At the Window | Piano bagatelle in 6/8

Run "uv run sophia-annotated.py" from the folder containing samples/.
Writes Sophia.wav (stereo, 44.1 kHz, 24-bit) and three MIDI files. Running
again replaces those four outputs. The original piano samples stay intact.

The right hand follows Sophia's attention. The left hand suggests what her
father hears in the same small gestures. To hear how much the bass changes
their meaning, compare measures 1, 5, 33 and 41, then listen to measure 57.

Piano samples: Salamander Grand Piano by Alexander Holm, via Tone.js.
https://tonejs.github.io/audio/salamander/ | https://creativecommons.org/licenses/by/3.0/
The renderer retunes, filters and mixes these recordings.
"""

from functools import lru_cache

import mido as m
import numpy as np
import soundfile as sf
from scipy import signal

# 1. Score -------------------------------------------------------------------
# One line per measure: left-hand voicing code, dotted-quarter beats per
# minute, base MIDI velocity, then six eighth notes grouped 3 + 3.
# C4 is middle C. Write accidentals as sharps. A plus joins simultaneous
# pitches, a dot rests, and a dash extends the last attack across one cell
# (even across the barline). A leading underscore silences the left hand.
# @ lines become MIDI markers. Comments and blank lines take no musical time.
# Measure numbers below start at 1. Times refer to this particular WAV.
score = """

@ At the window
# 1–16 | 0:00 | Sophia reads by the window. Let the listener find the pulse.
# The opening call rises a fourth, then a sixth. The high F# arrives early,
# as does the E tied across the barline. The brief A on the way up becomes
# the resting place on the way down. Leave both bars entirely to her.
_ 47 53 E4 A4 F#5 - D#5 E5
_ 45 49 - G#4 B4 A4 - -
A 50 46 . . . E4 - C#4
D 47 44 B3 - - . . .
# 5 | The father joins her. The same F# is now a sixth above A.
# D# gives the familiar major harmony a momentary Lydian brightness.
A 52 57 E4 A4 F#5 - D#5 E5
E 50 51 - G#4 B4 A4 - G#4
F 49 52 C#5 - B4 A4 - E4
D 44 47 F#4 - - . . .
C 53 55 E4 G#4 E5 - C#5 B4
F 54 53 - A4 C#5 B4 - A4
B 56 58 F#4 B4 G#5 - E5 F#5
E 48 52 - B4 C#5 D5 - B4
# 13 | D major turns to D minor. Listen for F# yielding to F natural
# in the accompaniment, a first hint of the darker turn to come.
D 52 56 A4 - C#5 E5 - A5
M 46 54 G#5 - F5 E5 - D5
A 44 48 C#5 - B4 A4 - -
E 41 42 G#4 - - . E4 G#4

@ A marginal note
# 17–32 | 0:40 | Something on the page amuses her. Short gaps, a faster
# pulse and lighter pedaling make the replies sound almost interruptive.
A 66 59 A4 . E5 C#5 . A4
D 70 57 B4 D5 F#5 E5 . C#5
B 72 62 B4 . F#5 D5 . B4
E 66 57 G#4 B4 D5 C#5 . B4
F 69 61 A4 C#5 F#5 A5 . G#5
C 70 60 E5 - C#5 B4 G#4 E4
D 72 63 F#4 A4 E5 D5 . C#5
# 24–25 | Hide the opening call across the barline. E and A are now
# pickup notes, so F# lands squarely on the next downbeat.
E 60 55 B4 - - . E4 A4
A 70 64 F#5 . D#5 E5 . A4
G 72 60 B4 . D5 G5 . F#5
D 71 65 E5 F#5 A5 B5 . A5
M 62 58 F5 - E5 D5 . A4
A 65 61 C#5 E5 A5 G#5 . E5
F 63 56 C#5 . A4 B4 C#5 E5
B 55 51 D5 - C#5 B4 - A4
Q 41 45 G#4 - - . . .

@ A thought she keeps
# 33–40 | 1:10 | A private thought. The original high F# now lands on
# the root of F# minor. Let the energy subside until a solitary A remains.
F 49 54 E4 A4 F#5 - D#5 E5
C 48 51 - G#4 B4 A4 - G#4
D 49 54 F#4 - A4 C#5 - B4
M 43 47 A4 - - . F4 E4
B 50 56 D4 F#4 D5 - B4 A4
F 47 52 - G#4 A4 C#5 - E5
Q 43 49 D5 - C#5 G#4 - B4
_ 37 42 A4 - - . . .

@ The possible
# 41–56 | 1:31 | Her father imagines possible futures. Over D major the
# same F# becomes the chord's third. The melody keeps its D# even though
# the bass has just sounded D natural. Let the two perspectives overlap.
D 52 59 E4 A4 F#5 - D#5 E5
A 54 57 - A4 C#5 B4 - E5
B 56 61 F#4 B4 G#5 - E5 F#5
F 54 59 - C#5 E5 A5 - G#5
G 57 65 G5 - D5 B4 D5 G5
D 58 67 F#5 - E5 A5 - F#5
E 56 70 G#5 B5 A5 G#5 - E5
H 49 64 D5 - - C#5 - B4
# 49–52 | The right hand grows a second voice in places. The ascent
# reaches E6 in bar 51, the highest note in the piece, then turns back.
D 55 68 A4+E5 - F#5 A5 - C#6
E 58 72 B5 - G#5 B4+E5 - B5
F 60 75 A5 C#6 E6 C#6 - A5
C 55 66 G#5 - E5 B4+C#5 - E5
D 54 64 A4+F#5 - A5 E5 - C#5
M 47 57 D5 - F5 A5 - E5
E 45 52 B4 - C#5 D5 - G#4
A 37 45 A4 - - . . .

@ Still reading
# 57–64 | 2:08 | Still reading. Repeat the opening pitches and durations
# with a softer touch. The listener can now supply the missing left hand
# from memory. The D major to D minor change returns in bars 59–60.
_ 47 49 E4 A4 F#5 - D#5 E5
_ 44 45 - G#4 B4 A4 - -
D 46 45 . . . E4 - F#4
M 42 44 F4 - E4 D4 - -
A 46 50 E4 A4 F#5 - D#5 E5
E 43 47 - G#4 B4 A4 - G#4
D 41 46 F#4 - A4 E5 - C#5
A 36 40 B4 - - A4 - -

@ From her father
# 65–68 | 2:30 | A last word from her father. Leave half a measure
# for the left hand before Sophia answers.
D 41 42 . . . A4 - E5
M 38 39 D5 - - . . .
# 67–68 | Stretch F# and omit D#. This time B stays beside C# while
# the bass supplies A. The added ninth leaves a question in the final chord.
A 36 40 E4 A4 F#5 - - E5
Z 30 36 B4+C#5 - - - - -
"""

# 2. Turn the score into two lists of notes ----------------------------------
# Each code selects four left-hand pitches, low to high. Codes are shorthand:
# F, C, B = F# minor, C# minor, B minor. M = D minor, Q = C#7, H = A7.
# Z leaves the third and ninth of the final chord to the right hand.
voicing = dict(
    A="A2 E3 A3 C#4",
    D="D2 A2 D3 F#3",
    E="E2 B2 E3 G#3",
    F="F#2 C#3 F#3 A3",
    C="C#2 G#2 C#3 E3",
    B="B1 F#2 B2 D3",
    M="D2 A2 D3 F3",
    G="G2 D3 G3 B3",
    Q="C#2 G#2 B2 E#3",
    H="A2 E3 G3 C#4",
    Z="A1 E2 A2 E3",
)


def key(s):
    return 12 * (1 + int(s[-1])) + "C D EF G A B".index(s[0]) + s.count("#")


# Store [start, duration, MIDI pitch, velocity] for each note. The first
# two fields count eighth notes. Indices 0 and 1 select melody and bass.
bars = []
markers = {}
notes = [[], []]
for line in score.strip().splitlines():
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    if line.startswith("@"):
        markers[len(bars)] = line[2:]
        continue
    chord, bpm, v, *cells = line.split()
    assert len(cells) == 6, line
    # i is zero-based. Revisit the pattern and pedal ranges below if
    # inserting or removing bars. Changing pitches alone is safe.
    i = len(bars)
    v = int(v)
    bars.append(int(bpm))
    for j, c in enumerate(cells):
        t = i * 6 + j
        if c == "-":
            for n in last:
                n[1] += 1
        elif c != ".":
            # Give the highest pitch of a written chord the clearest voice.
            # The six offsets shape the accents within each bar.
            last = [
                [t, 1, key(s), v + [2, -4, 3, 0, -5, -2][j] - 5 * k]
                for k, s in enumerate(reversed(c.split("+")))
            ]
            notes[0] += last
    if chord == "_":
        continue
    keys = list(map(key, voicing[chord].split()))
    # Digits index the voicing from 0 (bass) to 3 (top). Dots skip attacks.
    # Alternate rocking figures, thin them out for the playful passage and
    # fill every eighth with flowing arpeggios in the broad central section.
    pat = "01.32." if i % 2 == 0 else "0.123."
    if 16 <= i < 32:
        pat = "0.2.3." if i % 2 else "0.32.."
    if 40 <= i < 56:
        pat = "012321" if i % 2 == 0 else "012313"
    # Leave space for the melody after the opening, at its return and
    # in the coda. Roll the final chord and hold each note to the end.
    if i in (2, 3, 58, 59, 64, 65):
        pat = "012..."
    if i == 67:
        pat = "0123.."
    for j, a in enumerate(pat):
        if a != ".":
            notes[1].append(
                [
                    i * 6 + j,
                    6 - j if i == 67 else (3 if j == 0 else 1),
                    keys[int(a)],
                    v - 14 + (2 if j == 0 else -3),
                ]
            )

# 3. Share one musical clock between MIDI and audio --------------------------
# At b dotted quarters/min, a quarter lasts 40,000,000 / b microseconds.
# The six multipliers sum to six. They redistribute time within each bar
# without changing its intended length (apart from MIDI rounding).
# Divide by 2 million to convert microseconds per quarter to seconds per
# eighth. times[t] gives the absolute time at the start of cell t.
tempo = [round(4e7 / b * k) for b in bars for k in (1.04, 0.96, 1, 1.02, 0.95, 1.03)]
times = np.r_[0, np.cumsum(tempo) / 2e6]


def midi(name, nb, parts, expressive):
    """Write a conductor track and one track per hand, up to nb bars."""
    # 480 ticks per quarter gives 240 per cell and 1440 per bar.
    f = m.MidiFile(ticks_per_beat=480)

    def track(label, ev):
        tr = f.add_track(label)
        prev = 0
        # MIDI uses elapsed ticks since the last event. Sort releases before
        # fresh attacks at the same instant so repeated pitches retrigger.
        for t, priority, msg in sorted(ev, key=lambda e: e[:2]):
            tick = round(t * 240)
            tr.append(msg.copy(time=tick - prev))
            prev = tick
        tr.append(m.MetaMessage("end_of_track", time=nb * 1440 - prev))

    ev = [
        (
            0,
            0,
            m.MetaMessage(
                "time_signature", numerator=6, denominator=8, clocks_per_click=36
            ),
        ),
        (0, 0, m.MetaMessage("key_signature", key="A")),
    ]
    ev += [
        (6 * i, 0, m.MetaMessage("marker", text=s))
        for i, s in markers.items()
        if i < nb
    ]
    ev += [
        (i, 0, m.MetaMessage("set_tempo", tempo=t))
        for i, t in enumerate(tempo if expressive else [800000])
    ]
    track("Fur Sophia", ev)
    for ch in range(parts):
        ev = []
        for t, d, p, v in notes[ch]:
            if t >= nb * 6:
                continue
            for z, a in [(t, v), (t + d, 0)]:
                ev.append(
                    (
                        z,
                        int(a > 0),
                        m.Message("note_on", channel=ch, note=p, velocity=a),
                    )
                )
        # Sustain controller 64 clears just before each new harmony.
        if expressive:
            for i in range(nb):
                for t, a in [(6 * i + 0.06, 100), (6 * i + 5.94, 0)]:
                    ev.append(
                        (
                            t,
                            2,
                            m.Message(
                                "control_change", channel=ch, control=64, value=a
                            ),
                        )
                    )
        track(["Sophia", "Accompaniment"][ch], ev)
    f.save(name + ".mid")


# The full performance carries tempo changes and pedal. The other files
# use 75 quarter notes/min without pedal for reuse in another project.
# The motif is just the first two bars of the right hand.
midi("Sophia", len(bars), 2, True)
midi("Sophia-motif", 2, 1, False)
midi("Sophia-grid", len(bars), 2, False)
print(
    times[-1],
    {s: round(float(times[i * 6]), 2) for i, s in markers.items()},
    flush=True,
)

# 4. Render the same notes directly to stereo --------------------------------
# Only the input samples use MP3. SoundFile reads them directly.
# Every third key was sampled, so the nearest recording is at most one
# semitone away. Cache retuned keys for repeated notes.
sr = 44100


@lru_cache(None)
def sample(p):
    k = 3 * round(p / 3)
    name = ["C", "Ds", "Fs", "A"][k % 12 // 3] + str(k // 12 - 1)
    x, r = sf.read("samples/" + name + ".mp3")
    assert r == sr
    # Shortening a sample raises its pitch. Fade in its first 80 frames
    # to avoid a click and partially balance levels across sampled keys.
    x = signal.resample_poly(x, round(1000 * 2 ** ((k - p) / 12)), 1000, axis=0)
    x[:80] *= np.linspace(0, 1, 80)[:, None]
    return x * (0.09 / np.std(x[:10000])) ** 0.7


# Keep the tiny timing differences and room reflections reproducible.
# Reserve three seconds after the score for the final decay.
rng = np.random.default_rng(173)
mix = np.zeros((int((times[-1] + 3) * sr), 2))
for ch, part in enumerate(notes):
    for t, d, p, v in part:
        # Leave 280 ms of lead-in. The left hand leads by 12 ms on average.
        start = 0.28 + times[t] + rng.uniform(-0.009, 0.009) - 0.012 * ch
        length = times[t + d] - times[t]
        # Approximate pedal resonance through the bar, shortening the tail
        # in the scherzando. Preserve held notes even across a pedal change.
        pedal = times[6 * (t // 6 + 1)] - times[t]
        if 16 <= t // 6 < 32:
            pedal *= 0.46
        hold = max(length * 0.93, pedal - 0.045)
        release = 0.21 if t // 6 < 67 else 0.85
        # Copy before shaping the envelope so the cached sample stays clean.
        x = sample(p)[: int((hold + release * 3) * sr)].copy()
        # Soften the attack of quiet notes while keeping the treble clear
        x = signal.sosfilt(
            signal.butter(2, 1500 + v * v * 1.15, fs=sr, output="sos"), x, axis=0
        )
        x *= np.exp(-np.maximum(0, np.arange(len(x)) / sr - hold) * 3 / release)[
            :, None
        ]
        x[-900:] *= np.linspace(1, 0, 900)[:, None]
        a = int(start * sr)
        mix[a : a + len(x)] += x * (v / 60) ** 1.83

# 5. Room and output ---------------------------------------------------------
# Mix three early reflections with a diffuse decaying tail. Slightly
# different delays in each channel give the piano a sense of space.
for c in range(2):
    t = np.arange(sr * 2) / sr
    ir = rng.normal(size=len(t)) * np.exp(-5 * t) * (t > 0.025)
    ir = signal.lfilter([0.25, 0.5, 0.25], [1], ir)
    ir *= 0.125 / np.linalg.norm(ir)
    for ms, g in [(14, 0.07), (26, 0.055), (39, 0.038)]:
        ir[int((ms + 3 * c) * sr / 1000)] += g
    mix[:, c] += signal.oaconvolve(mix[:, c], ir)[: len(mix)]
# One gain for both channels preserves the stereo balance and the
# contrast between the quiet opening and the crest. Peak about -2.6 dBFS.
mix *= 0.74 / abs(mix).max()
sf.write("Sophia.wav", mix, sr, subtype="PCM_24")
print("Wrote Sophia.wav, Sophia.mid, Sophia-grid.mid and Sophia-motif.mid")

# vim: set et ff=unix ft=python nocp sts=4 sw=4 ts=4:
