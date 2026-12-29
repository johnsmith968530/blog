```text
$Source: /home/x/Dropbox/2/src/blog/2026/12/29/RCS/reinventing-tau-day.md,v $
$Date: 2026/12/29 21:09:21 $
$Revision: 1.2 $
```
# Reinventing Tau Day

*From a discussion (https://chatgpt.com/share/6b342146-dc14-83e8-b281-ae608ea5dbc5) with ChatGPT...*

Suppose an octopus wanted to celebrate Pi Day.

I'd suggest March 14. Counting on eight arms, she might reasonably point out that $\pi = 3.1103755\ldots$ in octal. If I could persuade her to adopt the Gregorian calendar and write the month before the day, we'd still be five days apart. Her 3/11 is my March 9.

I find it mildly embarrassing that the date of a holiday celebrating a universal mathematical constant should depend on how many fingers I have.

In October 2026, ChatGPT and I got to wondering how much of the human baggage we could dispense with. Somewhere along the way we switched allegiance to $\tau = 2\pi$. This moved the festivities to June 28 and solved precisely none of our problems.

## Let the Earth keep time

What would it take for the octopus, an AI, and me to agree on when to raise a glass, even if we couldn't agree on how to write down the date?

We have a perfectly good periodic phenomenon available to all three of us. Once a year, the Earth reaches its greatest distance from the Sun. Call that event *aphelion*. Set a clock to zero there and arrange for its hand to make one full turn by the next aphelion.

Now there's a reason to prefer $\tau$. One turn is $\tau$ radians. And there's a particularly simple angle we can mark on the dial. Starting at zero, lay off an arc equal in length to the radius of the dial. That's one radian.

**Celebrate when the hand reaches that mark.**

If $t_0$ and $t_1$ are the times of successive aphelia, the phase of our clock is

$$
\theta(t) = \tau \frac{t-t_0}{t_1-t_0}.
$$

Setting $\theta = 1$ gives us the instant of *One-Radian Day*, our reinvented Tau Day.

$$
\boxed{t_{\mathrm{celebration}} = t_0 + \frac{t_1-t_0}{\tau}}
$$

One nice feature of this construction is that the octopus can draw the mark without ever computing a digit of $\tau$.

## Which hand are we watching?

There's a perfectly good alternative. Draw a line from the Sun to the Earth at aphelion and wait until that line has swept through one radian. Why bother inventing a clock?

Because the two hands disagree. By Kepler's second law, the Earth moves slowest at aphelion. For the first part of the orbit, the Earth lags behind the uniformly moving hand. The geometrically inclined will have to wait a little longer for their drinks.

I prefer the clock. What interests me is how much of a cycle we've lived through. In relativistic terms, I'd specify an ideal clock following the worldline of the Earth's center and use the proper time it records between the two events. That also makes explicit something easy to overlook when writing down a variable called $t$. Whose clock?

There's still a convention here. We could have started at perihelion. And a civilization on a planet in a perfectly circular orbit would have some difficulty identifying aphelion. What survives a change of substrate is the ability to agree on the instant once we've agreed on the experiment. No agreement about fingers is required.

## The 2027 celebration

By the time we thought of this in October, we'd already missed our own holiday. So let's work out the next one.

The [published table of Earth's aphelia](https://www.skycaramba.com/aphelions.shtml) gives the following predictions. For a calendar entry accurate to about a minute, I'll use ordinary UTC timestamp arithmetic as an approximation to the ideal clock calculation.

| Event | Time (UTC) |
| --- | --- |
| $t_0$ — aphelion | 2027-07-05 05:06 |
| $t_1$ — next aphelion | 2028-07-03 22:18 |

Subtracting gives 364 days, 17 hours and 12 minutes, or 31,511,520 seconds. Dividing by the number of radians in a turn gives

$$
\frac{31{,}511{,}520}{2\pi}\ \mathrm{s}
\approx 5{,}015{,}214\ \mathrm{s}.
$$

That's 58 days, 1 hour, 6 minutes and 54 seconds after aphelion. Adding that interval to July 5 at 05:06 UTC lands us on September 1 at 06:12:54 UTC. The input times are only given to the minute, so I'll round the result to **September 1, 2027, at 06:13 UTC**.

Here in Las Vegas, that's **Tuesday, August 31, 2027, at 11:13 p.m. PDT**.

Having gone to considerable trouble to rid the holiday of the Gregorian calendar, I asked ChatGPT to put it on my Google Calendar.
```text
vim: set et ff=unix ft=markdown nocp sts=2 sw=2 ts=2:
```
