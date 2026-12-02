# fInk

Draw one closed outline, and fInk writes it as one Fourier series. A chain
of turning circles then draws it again in front of you.

## How it draws

- **One formula.** Read each point (x, y) as the complex number x + iy, and
  the whole outline is `z(t) = Σ r·e^(i(kt + φ))`.
- **One chain.** Each term is a circle of radius r that turns k times for
  every turn of t (backwards when k is negative), starting at angle φ. Each
  circle rides on the rim of the one before, largest first.
- **The last tip is the pen.** One turn of t traces the whole outline.

Press left and right to add or remove terms. One term gives a circle, a
handful a rough sketch, a few dozen a close copy. The curve and the circles
change together; press Select to read the whole formula full screen, with
the newest term highlighted.

## Your library

- **Silhouettes:** eight built-in shapes, from a heart to the letter π.
- **My Drawings:** press confirm to put the pen down, draw with the left
  stick, fine-tune with the D-pad, and press confirm again to close the
  outline. Name it with the on-screen keyboard. Its stroke, coefficients and
  chosen number of terms are saved for next time.

## Share

Press Y on any curve for a QR code. Scan it with a phone to open
[idy.github.io/fink](https://idy.github.io/fink/), replay the same curve and
copy its formula.

## Credits

Interface fonts: Atkinson Hyperlegible (Braille Institute) and Fink Kai, a
subset of LXGW WenKai, both under the SIL Open Font License 1.1.
