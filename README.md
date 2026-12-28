# Quiltfall

A cozy browser game for two people: cats, a patchwork quilt, and a little
friendly rivalry. Place kittens, nudge your partner off the bed, and grow a
winning line of cats. Play together on your phones, with bouncy moves and a
little victory dance.

<p align="center">
  <img src="web/hero.svg" width="360" alt="Peach and sage cats perched on a blue patchwork quilt">
</p>

<p align="center">
  <img src="docs/images/quiltfall-game.png" width="260" alt="Quiltfall on a phone: two players, a blue quilt, and kittens ready to nudge">
  <img src="docs/images/quiltfall-celebration.png" width="260" alt="The victory screen with a crowned cat and two celebrating kittens">
</p>

**Two phones · One invite · Saved after every move**

## Start a game together

Open [Quiltfall](https://quiltfall.fly.dev) in your phone's browser. Enter your
name, start a game, and send the invite link to your partner. They open it and
tap **Join the quilt**. No accounts or app installation are needed.

The public instance keeps games and stats on a persistent volume. During a
server redeploy, open games briefly pause and resume automatically. The
[hosting guide](HOSTING.md) covers deployment and backups.

Use separate phones or browsers: ordinary tabs in one browser share the same
player. Keep using the same browser and server address to find your saved games.

## How to play

### Place a piece

Each player starts with **eight kittens** and takes turns placing one piece on a
**6×6 quilt**. Select **Kitten** or **Cat** from your pool, then tap an empty
square. You can only place a kind you have available. Moves are final.

### Nudge your neighbors

A newly placed piece nudges every adjacent piece **one square directly away**,
including diagonally. Kittens nudge kittens; adult cats nudge both kinds.

- A kitten cannot move an adult cat.
- If the destination is occupied, that neighbor stays put.
- All nudges happen together; they never cause another nudge.
- A piece knocked off the quilt returns to its owner's pool.

Watch for the edges: a well-placed kitten can send several neighbors tumbling!

### Grow kittens into cats

After the nudges, a straight line of **three pieces belonging to either player**
graduates its kittens into cats. Lines can be horizontal, vertical, or diagonal,
and may mix kittens and adult cats. All three pieces return to their owner's
pool as cats, ready for later turns. You can clear an opponent's cats by nudging
them into a line with a kitten: that line graduates immediately, before their
next placement.

A line graduates automatically when it is its owner's only available choice.
Otherwise, that player chooses one highlighted group and taps
**Confirm selection**.
Resolve the placing player's graduation first, then the opponent's, rechecking each player until no eligible groups remain. Finish both players' choices before the
next placement. This immediate opponent graduation is a Quiltfall rule variant.

If all **eight of your pieces** are on the quilt after all nudges and both players’ graduations and at
least one is a kitten, you can tap a ringed kitten to retrieve and upgrade
it, or tap an adult cat to return it to your pool.
Resolve the choice before your
partner's turn begins.

### Win the quilt

Finish your own placement and nudges with either:

- **Three adult cats in a straight line**, or
- **All eight adult cats on the quilt**.

Only the player taking the turn can win. The winner gets a crowned cat and a
little celebration; both players can choose **View final quilt** to inspect the
last position. You can also resign; that gives your partner the win.

## Review a finished game

Choose **Analyze game** on the result screen. Tap the advantage graph or
choose a decision to see its rank, replay the move, and compare it with
**Show best move**. Positive scores favor Peach and negative scores favor
Sage. Suggestions are estimates unless the review shows a forced win.
Resignation is ungraded. Older games only have the moves saved since
history recording began.

The review checks promotions, usable reserves and winning replies. It
uses familiar cat formations to try attacks, then checks every legal defense
and graduation choice before calling a win forced. A missed win and a
position where every move loses receive different grades.

[Open Move Studio](https://quiltfall-studio.flaredolm5.chatgpt.site/) to
try other moves in 64 simulated games. [Defend against D4 at move 45](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=45&pick=cD4),
[see how Sage can prevent F4 on move 50](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=50&pick=cC1),
[compare C6 and F4 against the same B5 reply](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cB5&pick=kF4),
[try any of the 27 defenses against F4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4&try=c),
[test the F4 → C4 → D4 variation](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC4&pick=cD4),
[compare two ways to separate Peach’s cats](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=48),
[test two winning moves](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=61&decision=34),
[find when all 29 defenses lose](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=23),
[test a promotion against a counterattack](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=64&decision=50&line=kE2&pick=cD4),
[compare the 13 players](https://quiltfall-studio.flaredolm5.chatgpt.site/matchups.html)
or read the [simulation study](docs/analysis.md).

## Keep playing

Choose **Play again with your partner** after a game. Your partner accepts on
the finished-game screen, and both phones open a fresh quilt with the same
players and colors. Each player starts with eight kittens again, and the
starting player is chosen at random. No new invite link is needed.

Rematch offers survive refreshes. Your partner can decline, or you can cancel
an offer while waiting. Previous games remain in your history.

## Saves and results

Your game saves after every move. Refreshing or sleeping your phone restores
the last saved board. Both local and public servers keep saves across restarts
and redeploys. **Your games** lists ongoing games,
finished results, games played, wins, and losses. Resignation counts as a loss;
unfinished games do not count toward results.

Your browser cookie remembers you. Clearing cookies, using a private window,
switching browsers, or changing the server hostname creates a separate identity;
a name alone cannot recover your games. If the server no longer recognizes an
old cookie, **Your games** offers **Clear old session** so you can explicitly
start fresh; this cannot recover earlier games. Share invites privately: the first
person to explicitly join takes the second seat. If copying a link is blocked,
the app selects it for you to copy manually.

Take your time. After ten seconds, the cats start to sway. The longer you
think, the livelier they dance. After a minute they knead the quilt and curl
up for a nap. Your next move wakes them up.

Your device's **reduced motion** setting turns off animations while
you think, during moves, and at the end of a game.

Missed a move? Choose **Replay last move** beside the move information to watch
the latest placement, nudges, and any graduation choices resolved so far. Either
player can replay it, including after refreshing or reopening the game. Replay
is visible only on your device and does not change the game. The live quilt
returns when playback finishes, or you can choose **Return to live** at any time.
A new game update stops replay so you can follow the current position.

With reduced motion enabled, use **Next step** to inspect still frames, then
**Return to live**. Finished games also offer replay and return to the final
quilt afterward. Only the latest move is saved; games already in progress start
recording at their next placement.

## Run your own quilt

The [hosting guide](HOSTING.md) covers local setup, connecting two phones,
release builds, SQLite backups, configuration, troubleshooting, development
checks, and optional Fly.io deployment.

## License

Quiltfall is licensed under the [Apache License 2.0](LICENSE).
Third-party license terms are included in `web/vendor/`.
