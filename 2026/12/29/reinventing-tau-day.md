```text
$Source: /home/x/Dropbox/2/src/blog/2026/12/29/RCS/reinventing-tau-day.md,v $
$Date: 2026/12/29 21:23:31 $
$Revision: 1.3 $
```
# Reinventing Tau Day

Suppose an octopus wanted to celebrate Pi Day.

I'd suggest March 14. Counting on eight arms, she might reasonably point out that $\pi = 3.1103755\ldots$ in octal. If I could persuade her to adopt the Gregorian calendar and write the month before the day, we'd still be five days apart. Her 3/11 is my March 9.

I find it mildly embarrassing that the date of a holiday celebrating a universal mathematical constant should depend on how many fingers I have.

In October 2026, ChatGPT and I got to wondering how much of the human baggage we could dispense with. Somewhere along the way we switched allegiance to $\tau = 2\pi$. This moved the festivities to June 28 and solved precisely none of our problems.

## Let the Earth keep time

What would it take for the octopus, an AI, and me to agree on when to raise a glass, even if we couldn't agree on how to write down the date?

Imagine a clock with a single hand. Set it to zero at *perihelion*, the instant the Earth comes closest to the Sun. Let it turn at a constant rate, completing exactly one revolution by the next perihelion.

Now there's a reason to prefer $\tau$. One turn is $\tau$ radians. Starting at zero, lay off an arc equal in length to the radius of the dial. That's one radian.

**Celebrate when the hand reaches that mark.**

If $t_0$ and $t_1$ are the times of successive perihelia, the phase of our clock is

$$
\theta(t) = \tau \frac{t-t_0}{t_1-t_0}.
$$

Setting $\theta = 1$ gives us the instant of *One-Radian Day*, our reinvented Tau Day.

$$
\boxed{t_{\mathrm{celebration}} = t_0 + \frac{t_1-t_0}{\tau}}
$$

The octopus can mark the dial without ever computing a digit of $\tau$.

## Why perihelion?

Our first draft started the clock at *aphelion*, when the Earth is farthest from the Sun. Both choices work equally well for an octopus. What made me change my mind was a question about an orbit on which nobody could celebrate a second Tau Day.

What happens if we let the Earth escape?

Consider an ideal Newtonian two-body orbit. Hold the semilatus rectum $p$ fixed and increase the eccentricity $e$ toward unity. The distances at closest and farthest approach are

$$
r_{\min} = \frac{p}{1+e}, \qquad r_{\max} = \frac{p}{1-e}.
$$

As the ellipse opens into a parabola, the far end recedes to infinity. The near end settles comfortably at $p/2$. Even a visitor on a hyperbolic trajectory gets a perihelion.

We've lost the holiday, of course. There's no next perihelion to set the rate of our clock. But we've kept our zero.

There's a pleasing economy to that choice back on the ellipse, too. The eccentricity vector points toward perihelion, and the uniformly advancing angle astronomers call the [mean anomaly](https://orbital-mechanics.space/time-since-periapsis-and-keplers-equation/elliptical-orbits.html) starts there. In the Keplerian model, the entire invitation fits into one equation.

$$
M = 1
$$

Physics leaves us free to start the clock at either end. I like the end we get to keep.

## Which hand are we watching?

Draw a line from the Sun to the Earth at perihelion. Why bother with a clock when we could simply wait for that line to sweep through one radian?

Because the two hands disagree. The Earth moves fastest at perihelion. By Kepler's second law, the Earth–Sun line sweeps out equal areas in equal times, so at small distances it sweeps through larger angles. Starting from perihelion, the geometrically inclined get their drinks first.

I prefer the clock. What interests me is how much of a cycle we've lived through. And relativity suggests a question that's easy to overlook when writing down a variable called $t$. Whose clock?

I'd use the proper time recorded by an ideal clock following the worldline of the Earth's center. Whatever we're made of, we can agree to consult the same clock. A perfectly circular orbit would still defeat us, of course. We'd have no way to tell where to set it to zero.

## The 2027 celebration

For the real Earth, I use the interval between two predicted perihelia. That interval varies from year to year, so a repeating calendar entry would gradually get us into trouble.

The U.S. Naval Observatory gives the following times for [2027](https://aa.usno.navy.mil/calculated/seasons?dst=false&submit=Get+Data&tz=0&tz_label=false&tz_sign=1&year=2027) and [2028](https://aa.usno.navy.mil/calculated/seasons?dst=false&submit=Get+Data&tz=0&tz_label=false&tz_sign=-1&year=2028). For this example I'll approximate the ideal clock calculation with ordinary UTC timestamp arithmetic.

| Event | Time (UTC) |
| --- | --- |
| $t_0$ — perihelion | 2027-01-03 02:33 |
| $t_1$ — next perihelion | 2028-01-05 12:28 |

Subtracting gives 367 days, 9 hours and 55 minutes, or 31,744,500 seconds. Dividing by the number of radians in a turn gives

$$
\frac{31{,}744{,}500}{2\pi}\ \mathrm{s}
\approx 5{,}052{,}294\ \mathrm{s}.
$$

That's 58 days, 11 hours, 24 minutes and 54 seconds after perihelion. Adding that interval to January 3 at 02:33 UTC lands us on March 2 at 13:57:54 UTC. The inputs are only given to the minute, so I'll round the result to **March 2, 2027, at 13:58 UTC**.

Here in Las Vegas, that's **Tuesday, March 2, 2027, at 5:58 a.m. PST**.

After all that effort to get away from March 14, we've made it all the way to March 2. The octopus and I agree on the instant. I suspect we may still disagree about the wisdom of getting up for it.
```text
vim: set et ff=unix ft=markdown nocp sts=2 sw=2 ts=2:
```
