# Quiltfall analysis and self-play study

[Open Move Studio](https://quiltfall-studio.flaredolm5.chatgpt.site/) to replay 64 games, try other moves and follow the replies. [Explore the matrix online](https://quiltfall-studio.flaredolm5.chatgpt.site/matchups.html), save the [standalone viewer](matchups.html) or download the [win rates](matchups.csv).
The viewer is a self-contained file. Select a cell for the actual results from each seat. The diagonal shows the first player's win rate in a mirror match.

![The row player’s win percentage against each opponent](matchups.png)

**In the published tournament, the engine had a winning record from either seat against every personality.** The tournament predates the final promotion and defense checks. In 2,400 games it won 2,337, lost 31 and left 32 unfinished. Adaptive had the closest record among completed games, winning 7 of 197 against the engine. Defensive had the most cutoffs, 9 of 200. These opponents use fixed priorities and much less search. The previous engine won 2,340 on the same openings. This test gives little evidence of a change in overall strength.

**How much did deeper search help?** In [600 paired games](engine-comparison.csv), the new search won 412 of 581 finishes (70.9%). It won 235 of 293 moving first and 177 of 288 moving second. The two versions used the same 16-input model and target of 10,000 visits per decision. The earlier prototype checked at most three placements beyond a candidate. Each of 300 fresh six-placement openings was played from both seats. The median finish was 51 placements, 140 lasted more than 60 and the longest took 93. Another 19 reached the 200-placement limit.

**What if the engine plays itself?** In [1,000 engine mirror games](engine-mirror.csv), the first player won 636 of 982 finishes (64.8%). The second player won 346. Among finishes the median was 51 placements, 220 (22.4%) went past 60, the 95th percentile was 71 and the longest was 100. Of the 18 games that looped, 12 repeated every two placements and six every four. The engine is deterministic after six random placements. We check for a repeat only when there is no active strategy. A repeat includes pieces, reserves, the player to move and any pending graduation. Perfect play from an empty quilt is still an open question.

**Does remembering a winning reply matter?** We played the [same 1,000 openings](strategy-comparison.csv) with both sides starting a new search every turn. Keeping a proven strategy changed the winner in 13 games and resolved two loops. Another 70 games had the same outcome but a different length. The two players share evidence in these self-play games. In tests against the personalities, the personalities choose their own replies.

In opening 57 the first 61 moves were identical. In [game 53](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=53&decision=62) the new search overlooked a win for Sage, chose cat C4 and lost on move 75. In [game 54](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=54&decision=62) Sage kept the cat D3 reply discovered while evaluating Peach’s B4. We verified all 54 legal defenses and 26,956 winning paths after D3. Sage can force a win by move 74. This verifies D3 even though the actual game illustrates only one of those paths.

**What did checking formations and tactics add?** In a [separate 600-game comparison](formation-comparison.csv) the engine won 299 games with the extra checks and 293 without them. Eight games reached 200 placements. Both versions used the same model, basic search and simulation budget. Of 300 new openings, 293 split the wins, four hit the limit in both games and three gave the updated engine both wins. Three decisive pairs give little evidence of an overall strength gain.

In opening 60, the engines agreed for 43 moves. In [game 51](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=51&decision=44), the previous engine chose cat B2 for Sage and lost on move 61. With the seats reversed in [game 52](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=52&decision=44), the new engine found cat C2. It pushes C3 to C4, creating a diagonal with D5 that can extend to B3 or E6. Only D3, D4 and E4 stop the immediate win. Sage still wins by move 54 against all 30 replies. A separate replay through the game rules verified 1,363 winning paths. The result with B2 alone does not prove that B2 loses against perfect play.

The matrix combines the personality league with a separate validation of the engine with strategy retention. It includes 4,000 games per distinct personality pairing and 10,000 per personality mirror. Engine pairings use 200 games each and 1,000 for the engine mirror. Each non-mirror opening is played twice, swapping players. All start with six random placements. Cutoffs are 300 placements for personalities and 200 when the engine plays. The first two 600-game comparisons isolate the searches by restarting both versions on each decision.

### When a winning bot made a losing move

We compared two released reviewers on 300 new openings, swapping seats for each one. Both kept their own proofs through the game. [Download all 600 games](reviewer-comparison.csv), including the moves and the first decision where the reviewers disagreed. Earlier was `e47039c` and Updated was `8a1f83d`. The replay grades include the later checks below. The recorded moves and results stay unchanged.

| Reviewer | Wins moving first | Wins moving second | Total wins |
|---|---:|---:|---:|
| Earlier | 193 | 99 | 292 |
| Updated | 195 | 101 | 296 |

In 278 openings the entire game was identical from either seat. In 292 openings each version won once, six went unfinished twice and Updated swept two. This small difference gives little evidence about overall strength. The median finish was 51 placements, 124 of 588 finishes went past 60 and the longest reached 87. The opening generator used the first six placements from the same procedure as [the earlier test](../examples/paired.rs), with seed offset 422678901. Games stopped at 200 placements or on a repeated position with neither reviewer following a proof. We replayed all 600 through the game rules.

In opening 59, [Sage’s E4 in game 55](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=55&decision=36) lets Peach win with C1 against all 60 replies. [C2 in game 56](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=56&decision=36) prevents that attack. Sage won the game on move 58. C2 is the only one of 64 placements without a proven loss. Neither side can force a win in the 15 placements after C2.

In opening 251, both reviewers missed the **only winning move for Sage**. Both bots reached the same board after Peach’s C3 on move 47. Each of the 54 legal placements now has a verified outcome.

| Sage’s move at 48 | What happens on the quilt | Proven outcome |
|---|---|---|
| [C2 in game 57](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=57&decision=48) | Peach’s C3 cat moves to C4. Sage’s D2 cat moves to E2. | Peach can win by move 57 with D1. |
| [D4 in game 58](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=48) | Peach’s C3 and E3 cats move apart to B2 and F2. | [Peach can take D3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=49&pick=cD3) and win by move 59. |
| [D3 for Sage](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=48&pick=cD3) | The same two cats move to B3 and F3. Sage occupies the key square first. | Sage wins by move 64 against all 26 replies. |

Peach played C3 instead of D3 on move 49 of game 58 and lost on move 76. Training on the game result alone would have rewarded Sage’s D4. To check the alternative we followed all defenses to Sage’s D3 through 313,754 winning paths. Peach has seven adults and the only kitten is already on E1, so only cats are available. Peach’s D5 can delay the win to move 64. A separate full-width check ruled out a quicker forced win. The reviewer finds the same unique win and all 53 refutations in each of the board’s eight orientations.

### When every defense loses

[Peach’s C3 on move 47](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=47) used to get a blunder because the search missed the reply to its own suggestion, C4. [Sage’s C3 after C4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=47&line=cC4&pick=cC3) wins by move 64. Even [taking D3 first](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=57&decision=47&pick=cD3) lets Sage win with A2 by move 60. We verified those two attacks over 34,683 and 9,405 winning paths. All 28 Peach placements lose. The reviewer gives Peach full credit for C3 and flags the missed win on Sage’s next turn.

Before updating the defense search, we checked every blunder in 62 games where one side of the comparison still depended on an estimate. In 70 reviews the engine found a win and had no proof for the recorded move. None of those recorded moves could force a win within the recommendation’s limit. In 88 reviews the recorded move lost and the engine suggested an unproven defense. **Ten suggestions also lost within the same limit.** Two games shared a position, leaving nine distinct boards to investigate.

We checked all 460 placements on those nine boards. The opponent can force a win after 433. The remaining 27 hold through the specified limits. Each limit counts the first defense. A move that holds through that point may still lose later.

| Game and move | Side | Limit | Legal placements | Defenses that hold | Revised advice |
|---|---|---:|---:|---:|---|
| [19, move 36](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=19&decision=36) | Sage | 12 | 60 | 16 | Cat E1 replaces cat C5 |
| [23, move 38](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=23&decision=38) | Sage | 10 | 56 | 5 | Kitten B2 replaces kitten C3 |
| [23, move 42](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=23&decision=42) | Sage | 12 | 56 | 0 | Forced loss |
| [23, move 46](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=23&decision=46) | Sage | 10 | 62 | 0 | Forced loss |
| [24, move 24](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=24&decision=24) | Sage | 10 | 56 | 6 | Kitten A1 replaces cat E5 |
| [30, move 40](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=30&decision=40) | Sage | 10 | 62 | 0 | Forced loss |
| [31, move 45](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=31&decision=46) | Peach | 14 | 28 | 0 | Forced loss |
| [45, move 22](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=45&decision=25) | Sage | 10 | 52 | 0 | Forced loss |
| [57](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=57&decision=47) and [58, move 47](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=58&decision=47) | Peach | 18 | 28 | 0 | Forced loss |

This corrected seven blunder grades on the defending turn and three on the preceding turn. In those three, the played attack wins against every defense. The three replacement suggestions are estimates among the moves that hold.

### When two different moves both win

In a [second comparison of 600 games](extended-comparison.csv), the longer search won 294 games and `8a1f83d` won 292. Fourteen were unfinished. The openings used seed offset 522678901. In 291 of 300 openings the entire game was identical with the seats reversed. There were 292 splits, seven pairs of unfinished games and one sweep for the longer search. The median finish was 51 placements, 134 of 586 finishes went past 60, the 95th percentile was 72 and the longest reached 88. These results are too close to establish a difference in overall strength.

In opening 130, the only sweep, Peach chose between two moves on turn 39. [Kitten B5 in game 59](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=59&decision=40) returns a Sage kitten from A6. Neither player can force a win in the next 12 placements. [Cat E3 in game 60](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=60&decision=40) pushes Sage’s E2 and E4 cats to E1 and E5. The regular review shows a win within 11 placements. An independent check found a win within nine, covering all 58 defenses and 228,927 winning paths. Peach won on move 47.

In opening 230, [Peach played D4 in game 61](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=61&decision=34) and [B5 in game 62](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=62&decision=34). D4 separates Sage’s cats on D6 and F6. It lets Sage retrieve a piece on 17 of 25 replies, but all eight choices of piece still lose. B5 instead pushes a kitten off A5. Both moves win by move 43. We verified 366,845 winning paths for D4 and 24,145 for B5. The number of paths depends on the branching and tells us nothing about which move is stronger.

The first review found B5 and wrongly graded D4 a blunder. The reviewer now gives the played move its own search when another move wins and the played move is unresolved. Both moves receive full credit. We replayed all 600 games and checked the first disagreement in each of nine openings. Only the grade for D4 changed. The download reports the corrected grades and preserves the original moves.

**A low estimate can hide another win.** In [game 4, move 35](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=4&decision=35&pick=cC2), Peach’s cat on C2 was sixteenth in the search order. Peach can force a win with C2, C3 or D3 within eleven placements. All three share first place. In [game 13, move 31](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=13&decision=31) there are eleven proven wins.

We searched the other options in positions with a proven win. Giving each move its own search found 41 additional wins. Sharing work across moves with a larger search budget found three more. We verified [all 44 choices on 17 boards](alternative-wins.csv) through 10,253,583 winning paths, including a manual graduation. The download gives the game, decision, placement number, previous order, move, both placement bounds, path count and the actions leading to the board. A smaller verified bound means the offline check found a quicker win. Neither bound guarantees the fastest possible win.

### When a promotion helps the opponent

In [game 63, move 23](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=23), Peach’s kitten B4 graduates B4, B5 and B6. That gives Peach its first three cats. Sage already has six in reserve. [Playing the first cat on E3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=24) pushes F2 off the quilt and D4 to C5. Sage can force a win by move 38 against **all 62 defenses**. The earlier reviewer suggested kitten D3 here. Sage could beat it with a cat on [C5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=23&line=kD3&pick=cC5) or [E5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=23&line=kD3&pick=cE5).

**Go back two moves.** [Peach’s B4 on move 21](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=21) knocks Sage’s B3 kitten onto B2 beside B1. Now [B3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=22) graduates B1–B2–B3 and gives Sage six adults. Even with every cat in reserve, Sage can win by move 38 against [all 29 defenses](reserve-defenses.csv). The review now marks 21 as the mistake and recommends kitten C3 there as an estimate. On 23 the grade is already **Forced loss**. Peach pays no additional penalty for promoting.

We replayed 122,637,024 winning paths for the 29 main answers and checked four additional attacks. A winning strategy can use different moves against the same defense. The E3 attack after B4 has 44,014,910 paths in the reserve study and 79,858,509 in the earlier proof below. Both cover all 62 legal replies. A path counts one sequence of defenses in a proof. The sequences share positions and do not measure win probability.

On move 25, [cat D3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=63&decision=25&pick=cD3) pushes E3 to F3. Sage’s D4 wins by move 36 against all 58 replies. Kitten D3 holds two placements longer, until move 38. Only seven of the [62 defenses](first-cat-replies.csv) last that long. By moves 25 and 27 Peach has already lost with best play, so the engine assigns no additional penalty.

[Game 64, move 48](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=64&decision=50) tests the idea behind Peach’s F4 in game 1. Sage’s recorded cat E2 lets Peach win with cat D3 by move 59. Kitten E2 looks better. It graduates D2–E2–F2 and returns two existing cats plus a new one, bringing Sage to four in reserve. Kitten C3 does the same along D2–C3–B4. But [Peach’s D4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=64&decision=50&line=kE2&pick=cD4) wins by move 61 against all 60 replies to either promotion.

Of [58 choices](promotion-replies.csv), 55 lose by move 59 and the two promotions lose by move 61. Only [Sage’s cat E3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=64&decision=50&pick=cE3) holds through move 61. It returns F2 and F3 and sends D2 to C1. Later outcomes are unknown.

### Testing on fresh openings

In [600 games with the initial defense checks](defense-comparison.csv), the reviewer won 298, lost 294 to `8a1f83d` and left eight unfinished. We used 300 new openings, switching seats for each one. Of the finished games, the median was 51 placements, 125 went past 60 and the longest reached 85. The two games were identical in 286 pairs. Only two pairs produced a sweep. Both favored the new reviewer, too little evidence for a general strength claim.

Both sweeps turned on Peach’s move 39. On opening 69, Peach used cat D2 instead of kitten B5. On opening 221 it used cat E4 instead of kitten B2. The cats win in nine placements against all 58 defenses on each board. We replayed 116,990 and 83,062 winning paths respectively. After the kittens, neither side can force a win in the next twelve placements on opening 69 or ten on 221. The comparison records the versions before the extra search for alternative wins.

In the [test of the longer defensive search](tactical-comparison.csv), the two reviewers first chose different moves on 128 of the 300 openings. On 98 boards the old choice lost by force while the new suggestion was still unresolved. In 24, both moves lost. In six, both won. On this sample the updated reviewer won 312 games and the earlier reviewer won 272. The 584 finishes had a median length of 54 placements, 157 went past 60, and the longest reached 85.

Each row covers 300 new openings with six random placements followed by a game from each seat. The first row compares `8a1f83d` against `e47039c`. Each later row compares that stage of development against `8a1f83d`. Different rows use different openings. The two games from one opening are paired. A sweep means the same version won from both seats. Identical pairs followed the same sequence of moves when the engines switched seats. Unfinished games reached a repeat or the 200-placement limit.

| Stage and game records | Seed offset | Won | Lost | Unfinished | Sweeps for / against | Identical pairs |
|---|---:|---:|---:|---:|---:|---:|
| [Carry winning replies](reviewer-comparison.csv) | 422,678,901 | 296 | 292 | 12 | 2 / 0 | 278 |
| [Longer attacks](extended-comparison.csv) | 522,678,901 | 294 | 292 | 14 | 1 / 0 | 291 |
| [Recheck defenses](defense-comparison.csv) | 622,678,901 | 298 | 294 | 8 | 2 / 0 | 286 |
| [Alternative wins](alternatives-comparison.csv) | 722,678,901 | 294 | 292 | 14 | 0 / 0 | 274 |
| [All replies through seven placements](reply-comparison.csv) | 822,678,901 | 295 | 281 | 24 | 7 / 0 | 217 |
| [Extend difficult defenses](tactical-comparison.csv) | 922,678,901 | 312 | 272 | 16 | 19 / 0 | 172 |
| [First cat and promotion checks](reserve-comparison.csv) | 1,022,678,901 | 311 | 282 | 7 | 13 / 0 | 153 |
| [Separate time for each last defense](final-comparison.csv) | 1,122,678,901 | 308 | 283 | 9 | 12 / 0 | 156 |
| [Verify every reserve defense](supply-comparison.csv) | 1,222,678,901 | 317 | 276 | 7 | 20 / 0 | 170 |

The latest completed [reserve trial](supply-comparison.csv) ended with 317 wins, 276 losses and seven unfinished games. The median finish took 55 placements, 166 went beyond 60 and the longest took 82. The final timing and promotion lessons came after this test. The matchup matrix and all paired results describe the versions tested at the time.

## What does the review measure?

The server records each accepted action in the same SQLite transaction as the game. Only a seated player can request history or analysis, and only after the game ends. Games already underway when recording started have partial histories. Resignation ends the game without a grade. The most recent move replay is still available separately.

Every placement and manual graduation starts with the board **before** that decision. The engine enumerates all legal choices, including alternatives for overlapping triples and single-piece retrievals. It checks the resulting positions for forced wins. A proof must cover every defense, including choices about which pieces to graduate. When a move displaces an opponent’s pieces, the opponent can be the one choosing a group.

The first pass tries up to six more placements after each candidate. Further passes explore forcing attacks and quiet interior cat placements up to eleven more moves ahead. If at least 90% of the choices already lose, the engine can extend the check to 15 placements including the candidate. This catches both a counterattack and cases where a position was already lost. A graduation choice consumes no placements.

The next pass uses attacks learned from **40 self-play games and 15 sets of longer attacks**. The training process groups successful attacks by the positions of the attacking player's adult cats, counting rotations and reflections together. It produced 18,436 candidate moves for 7,788 formations. A match can suggest an attack even if the other pieces, reserves or player colors differ. The solver checks occupancy, the piece in reserve, all displacements and every defensive choice on the actual board. A suggestion alone has no effect on the score.

The formation search shares a budget of four million placements and graduation choices across all candidates for each side. It normally tries attacks of up to 15 placements. A longer example can extend the formation pass to 17. The reserve search allows up to 21 further placements. When only one move remains without a proven loss, the reviewer follows up to two additional decisions, counting a graduation as zero placements. It only calls a move the sole winning choice once it has proved that move wins and every alternative loses. For proofs of 19 placements or more, the reviewer uses a separate budget of eight million steps to check whether a win in 17 or a loss in 18 is possible. Before reporting a missed win the review also checks the played continuation from the next decision. This can extend a proof by one placement.

A tactical check tries the leading estimates first. It can revisit all 36 squares, including quiet moves on the edge. The engine checks for a win within nine placements when the player has at least four adults in play and one in reserve. When at least 90% of the choices lose, it also checks whether the opponent can win in nine more placements after any remaining defense. This continues even if another choice already wins. It also checks whether a shorter win is available for a move with an existing proof. Each direction has its own limit of 3.2 million placements and manual choices.

**Learning which attacks to test.** We generated 197,719 examples from [49 sets of defenses](../examples/proof/defenses.txt). The first nine cover suspected false blunders, 36 cover replies to additional winning moves, two test large reserves, and two cover the setup and short replies to F4. We then extracted another 264,665 examples from [48 proposed attacks](../examples/proof/reserves.txt). These include first-cat threats, counterattacks after C6 and the B5 reply. Full-width search orders moves by threats, material and position. It retains every legal move. Before training, a separate traversal of the game rules verifies every defense, including manual graduations. A final pass joins the individual defenses into a recommendation for the preceding move only if it can replay a winning line against every reply. The [training script](../scripts/responses.py) groups attacks by the shape of the attacking cats under rotations and reflections. For each shape it learns a decision tree. Each split asks whether a square contains a friendly kitten, an opposing cat or an opposing kitten. It chooses the split that best separates the attacks by weighted Gini impurity. It stops with two or fewer moves or when no further split is possible.

The 664,038-byte model covers 11,405 shapes, with 63,795 splits and 109,804 proposed moves across 75,200 leaves. It stores no game numbers, player names, scores or winners. In the first experiment on game 63, ordering attacks by formation alone took 438,525,012 search steps. The trees proved the same win in 86,026,630 steps. Game 63 is a training example. The paired matches on fresh openings test whether these changes transfer.

**Testing the actual board.** After a loss taking at least six placements to prove, the reviewer tries these attacks against unresolved defenses and then looks for quicker wins. It can also try long attacks with five or more opposing cats. It resolves pending graduations before using a tree and checks reserves and every legal defense. The search starts with 18 million steps, counting placements and graduation choices. If an attack succeeds only on a retry beyond eleven placements, the reviewer adds a one-time allowance of 90 million for the other defenses.

A separate pass allows all attacks for seven more placements. Its budget is 12 million steps with at least three opposing adults, including reserves, and 800,000 otherwise. When a known loss takes eight placements or more, the reviewer looks two placements further. It tries likely attacks first, with 14 million steps, then allows every attack with six million. If at least 90% of choices lose, each remaining defense gets its own 16 million steps for the first of these two passes. This keeps a difficult defense from hiding a winning reply to another. For example, after [Sage’s D6 in game 45](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=45&decision=23&pick=cD6), Peach can win with C4 and a manual graduation.

With three or more adults, the reviewer also tests the leading estimate for a win in eight or ten further placements. When a player has at least five adults, all in reserve, there is no adult formation to match. The reviewer tries the leading placement if it is a cat and tests up to fourteen more placements with a 100 million step limit. It does this both on the attacking turn and when checking the opponent’s leading defense one turn earlier.

The reviewer also checks every defense against proposed attacks when the opponent has five or more adults all in reserve. It starts with 18 million steps and adds 130 million once a win is found. It checks the preceding graduation, so a move that enables a winning promotion can be identified two turns earlier. When only the last cat is available, a kitten can be the move that retrieves the others. The search can also use a long attack learned from a different position. In each case the actual answer must work on the board being reviewed.

When a win is known, other moves can win too. For attacks beyond the initial six-placement search, the engine checks the other candidates against the same deadline. It shares a budget of 20 million placements and manual choices for learned replies and six million for a second search that can find new attacks. It ranks all verified wins first and shows the shortest proven limit first within that group. A focused check for the move actually played still runs if needed. A newly confirmed winner gets the same rank and credit as the others.

**Keeping a winning line.** A search started on a later turn can run out of time before finding the same winning reply. The reviewer keeps the most recent independent proof for the actual move. Every defense is covered. The winner needs to play a verified continuation. If the winner plays a different move, the engine can spend up to six million further placements and manual choices checking whether that move also wins in time. It makes the same check for a newly discovered win even without an earlier proof. An independently verified alternative starts its own strategy.

The proof is tied to the exact position, including reserves, piece identities, move count, turn and pending choices. The reviewer can repeat the original search to recover the correct reply to a particular defense. On a direct jump it looks back to the latest proof within the search horizon, then checks the intervening decisions. A manual choice consumes no placements. The server never runs the unrestricted offline solver.

The search has separate work limits by depth. The deeper passes can omit attacking choices. They always include every legal defense in any successful proof. A limit produces an unresolved position. A win in at most 11 placements can have a shorter solution. The engine can miss a different winning move or a longer forced loss. When you try an unresolved alternative to a known win in Move Studio, the browser can run the same bounded check on your move. A successful check awards full credit. An unsuccessful check leaves the estimate in place.

Unresolved candidates share a target of 10,000 Monte Carlo tree search visits, rounded up to give each initial choice the same budget. UCT selects replies for the player making the decision. The first unseen node or a depth of 16 decisions ends a visit. Leaf evaluation resolves pending graduations before using the self-play model. After every reply has been visited, the estimate weights the strongest reply’s initial evaluation at 65% and the simulated average at 35%. With incomplete reply coverage it uses the average. A fixed seed makes the result repeatable. The server serializes CPU work off the async executor and caches 512 results until restart.

**One defense left.** If exactly one choice still has no proven loss, the reviewer searches the next decision from the board that choice creates. It follows up to two such decisions, including manual graduations. If the next chooser has a proven win, the surviving move gets that verdict. If every reply loses, it is a verified win for the other player. Otherwise the estimate comes from the best reply. The extra pass never counts a manual graduation as a placement.

In [game 2, move 61](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=2&decision=61), Peach’s D3 had been the last unresolved choice. At 62, Sage’s [cat A4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=2&decision=62&pick=cA4) had also been unresolved. Playing it reveals [25 losing replies](a4-replies.csv). Of these, 24 lose immediately. C1 loses to D1 by move 74, with 1,545 winning paths. This settles both earlier moves. Peach had already lost at 61. Sage gave up a forced win by playing E1 at 62.

The graph starts at the best estimate for the opening, followed by the score of each choice actually played. It uses **20 × Peach’s estimated win fraction − 10**. Zero is even, positive favors Peach and negative favors Sage. Five percentage points equal one graph point. Proven outcomes have separate labels. A fresh search can change the estimate at the next decision. The move card compares the played and recommended choices from the same board.

Rank is one plus the number of clearly stronger choices. A difference of at most one percentage point earns equal credit when the proof status is the same. The grade cutoffs in percentage points lost are 1, 3, 6, 12 and 20 for Best, Excellent, Good, Inaccuracy and Mistake. A larger loss, missing a proven win or allowing a proven defeat when another option has no known defeat gives a Blunder. Refuted choices tie for last place. If all moves lose, the grade is Forced loss. All guaranteed wins earn full credit. Proof length breaks ties for the suggested move. Accuracy is 100 minus the average points lost across that player’s decisions.

### How reliable are the estimates?

We rechecked the 1.14 multiplier on [a separate set of games](calibration.csv) during development. Of 60,000 games, 59,182 finished. On the 42,656 decisions without proofs, the Brier score improved from 0.19275 to 0.19240. Against different personalities it improved from 0.17745 to 0.17633. In mirror games it worsened from 0.20763 to 0.20803. This test predates the last timing lessons. Proofs are excluded from calibration.

We played 60,000 additional games with the 12 personalities, half mirror games and half rotating through different opponents. Of 59,247 finishes, we sampled one played placement per game after the six random opening moves. We excluded decisions already resolved by the proof search, leaving 43,845 estimates. The training, validation and test groups contained 26,306, 8,730 and 8,809 estimates. For each pair of game indices, all 12 starting styles stay in the same group.

Fitting a single multiplier to the log odds gave 1.14, keeping even positions at 50% and preserving the order of moves. We kept it after the validation Brier score fell from 0.18819 to 0.18770. The Brier score averages squared prediction errors, so lower is better.

| Held-out games | Decisions | Raw | Calibrated |
|---|---:|---:|---:|
| All | 8,809 | 0.19060 | 0.19036 |
| Different styles | 4,368 | 0.17532 | 0.17440 |
| Same style | 4,441 | 0.20563 | 0.20605 |

The overall improvement was small. The estimate got slightly worse in mirrors. In the 70–80% range the average estimate for Peach was 75.0% and Peach won 73.7% of 1,010 games. Estimates describe the simulated population. They cannot predict a particular human’s moves or establish a forced result.

## What changed in the Prevention replay?

[Play the original position at move 51](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51) or [try the F4 → C4 → D4 variation](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC4&pick=cD4). The game counts placements from one. To find a particular board, use the piece and square as well as the number. The [archived replay](https://quiltfall-replay.flaredolm5.chatgpt.site/) preserves the earlier analysis.

| Move | Played | What the new checks found |
|---|---|---|
| 34 | Sage kitten E3 | Four of 60 replies promote Peach kittens. Either piece on D3 prevents an immediate gain. The engine narrowly favors kitten C4, which allows two one-cat gains. That ranking is an estimate. |
| 41 | Peach kitten C5 | A cat on C5 pushes B5 to A5 and prevents the graduation. Neither C5 placement gives either side a forced win within 12 more placements. Cat D3 and cat D5 both leave cats on D1, D3 and D5 and force a win by move 49 against all 28 replies. |
| 42 | Sage cat C4 | Cat D3 keeps the cats off the edge and threatens A2. Peach can answer with cat C3. The regular search favors D3. At a million visits B2, C4 and D3 were within one percentage point. |
| 44 | Sage cat A5 | Cat E5 forces a win within five placements. A5 gives Peach a forced win with D4. |
| 45 | Peach cat C4 | [Cat D4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=45&pick=cD4) pushes C5 to B6 and D5 to D6, prevents the B5 promotion and forces a win by move 59. C4 remains unresolved. |
| 50 | Sage cat D3 | [Cat C1](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=50&pick=cC1) is the only defense that holds through move 69. D3 puts Peach’s E3 cat on F3, setting up F4. |
| 51 | Peach kitten E3 | E3 removes Sage’s F2 kitten. Sage can force a win with cat C4 against all 24 Peach placements. Kitten F4 graduates F3–F4–F5, returning two adults and adding one. All Sage pieces stay put. F4 wins by move 71, the only winning placement. |
| 52–54 | Sage cat A3, Peach cat C3, Sage kitten D4 | A3 returns three cats to Peach. C3 then wins by move 67. All 52 Sage defenses lose, so move 54 costs no additional points. |
| 55 | Peach cat F2 | F2 keeps a verified win within 13 placements. B3, D3 and D4 win within five. C4 also wins. |
| 58 | Sage cat E3 | [Cat E3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=58) wins by move 70 against all 56 replies. Each of Sage’s other 27 moves lets Peach force a win. |
| 61 | Peach cat E4 | C3 or D3 forces a Peach win within three placements. E4 instead gives Sage a forced win with D3. |

**Cat D3 on move 34 is a close alternative.** The engine ranks it within one percentage point of kitten C4 and gives both full credit. Cat D3 prevents all immediate Peach promotions and winning threats. In the short simulations, Peach gained a cat within four more placements in 42.5% of the D3 trials and 96.7% of the C4 trials. Sage gained a cat within eight in 6.6% after D3 and 33.1% after C4. These are competing advantages. Neither move has a proven result.

**On move 45, only C4 and D4 avoid an immediate defeat.** The earlier search favored D4 by 8.5 percentage points but missed the win. The difficult defenses were cat C3 and cat E3. After C3, Peach can force a win with cat D3. After E3, Peach can force a win with cat D4. Together with the other 52 replies, these make D4 a verified winning choice. The engine now grades C4 as a missed win. It does not claim a forced defeat after C4.

**If Peach plays kitten F4 at 51**, the F2 kitten makes all the difference. Sage’s cat C4 pushes D3 to E2 and forces a graduation on D2–E2–F2. Peach can now play a cat at D4. That pushes C4 to B4 and E4 to F4 and leaves two more cats in reserve. If Sage repeats C4, D4 wins on D4–E4–F4. Every one of Sage’s 28 replies to D4 loses within ten further placements. A full replay of this strategy checked 35,210 terminal paths. Cat D3 also wins by move 63. Cat E5 wins by move 67 against all 60 replies.

**One turn earlier, Sage could prevent the combination.** Of [26 moves on turn 50](move50-replies.csv), 23 lose by move 63. Cat C3 loses to kitten F1 by move 65. D3 loses to F4 by move 71. Only C1 remains unresolved. After [C1 and F4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=50&line=cC1&pick=kF4), F3 stays empty and Peach gets no cats back. Sage wins by move 54 with C3 against all 23 kitten replies. [Kitten C4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=50&line=cC1&pick=kC4) instead graduates B4–C4–D4 and recovers three cats. After C1, neither player can force a win through move 69. This is a limit on the search and leaves the eventual winner open.

**F4 is the only winning move.** The game and Move Studio both find a Peach win by move 71 against [all 27 replies](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4&try=c). Sage can win by move 70 against every other Peach placement. We verified the F4 strategy by replaying 2,493,491 paths through the game rules, including every opposing choice of graduation. Sage can beat Peach’s kitten C3 with cat E1 within 13 more placements and kitten E6 with cat C6 within 15. A shorter search had left both F4 and C6 open. F4 ranked first at 10,000, 50,000, 250,000 and one million visits. We verified [all 25 choices](move51-choices.csv) with the game rules. The 24 losing moves have 51,313 winning paths for Sage in this study. Two lose immediately and 18 more lose by move 54.

Give Sage the same reply, cat B5. It shifts Peach’s cat from B4 to B3 in both positions.

| Peach at 51 | Cats in reserve at 53 | What Peach can do |
| --- | ---: | --- |
| [Kitten F4, cat B5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cB5&pick=cC4) | 3 | Cat C4 wins immediately on A2–B3–C4. |
| [Kitten C6, cat B5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cB5&pick=kF4) | 0 | F4 retrieves three cats one turn too late. Sage can win by move 70. |

After C6 and B5, [23 of the 24 replies](b5-replies.csv) lose within four placements including the defense. If Peach plays F4, [Sage’s cat A6](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cB5,kF4&pick=cA6) pushes B5 onto C4. Now [49 of 50 replies](a6-replies.csv) allow Sage to win immediately. Only [cat E2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cB5,kF4,cA6&pick=cE2) buys time. C6 had moved Sage’s D5 kitten to E4, so E2 graduates C2–D3–E4. Sage can play [cat C2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cB5,kF4,cA6,cE2&pick=cC2) and win against all 56 defenses.

The [first pass](move51-replies.csv) examined all 51 replies to F4 and C6 through move 68. Peach can win by then after 24 of 27 replies to F4. A full-width search of the other three, cat C2, C3 and F3, ruled out a forced Sage win through move 70. Peach also cannot win by move 69 against these three defenses. Going two placements deeper reveals a different winning move against each.

| Sage at 52 | Peach at 53 | Sage’s choices at 54 | Latest finish with best defense |
|---|---|---:|---:|
| Cat C2 | [Cat C3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC2&pick=cC3) | 26 | 71 |
| Cat C3 | [Cat D2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC3&pick=cD2) | 27 | 71 |
| Cat F3 | [Cat C2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cF3&pick=cC2) | 29 | 71 |
| Cat C4 | [Cat D4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC4&pick=cD4) | 28 | By 63 |
| Cat B5 | [Cat C4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cB5&pick=cC4) | 0 | 53 |

On this board Peach and Sage alternate placements. Only the placing player can win. Ruling out a Peach win by 69 and proving one by 71 makes 71 the earliest guaranteed finish from move 51. Sage can lose much sooner.

**Giving away a promotion can win.** After [F4 and Sage’s cat F3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cF3&pick=cC2), play cat C2. Peach gets D1 back. Sage’s cat moves from D3 to E4 and D5–E4–F3 must graduate. Sage owns seven adults but has just two on the quilt, down from four. Peach can win by move 71 against [all 29 replies](f3-replies.csv). Fifteen allow an immediate win and 11 more lose within three more placements. Only [cat C3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cF3,cC2&pick=cC3) holds out past move 63. Peach can answer with cat D4.

**Sometimes the kitten goes first.** After C6 and [Sage’s B1](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cB1&pick=kC2), Peach gets its A2 cat back. Kitten C2 keeps that adult available without moving B1, D1, D2 or D3. Peach can win by move 69 against all 23 replies.

**F4 one turn later.** C6 gives Sage a win with B5, but Sage has to find it. Against [C5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cC5&pick=kF4) or [D5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cD5&pick=kF4), Peach’s F4 wins by move 69. After C5, both players graduate. After D5, only Peach does. If Sage chose C1, [kitten C3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cC1,kC3&pick=g2) lets Peach take back the C6 kitten as a cat and win by move 69.

[After C4, Sage can defend with B3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=45&line=cC4&pick=cB3). It knocks Peach’s A2 cat off and pushes C4 to D5, graduating the C6 kitten with the cats on D5 and E4. Peach gets four cats in reserve but has only D1 left on the quilt. Peach cannot force a win by move 59 against this defense. Sage’s cat D3 and cat D4 also hold through that deadline.

**Why the old top defense loses.** The first search recommended Sage’s cat C3 after F4. The search through move 69 verified that Peach could not win that quickly. But [cat D2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC3&pick=cD2) pushes Sage’s cats to B4 and F4. Of [27 defenses](d2-replies.csv), only cat B5 lasts past move 69. It pushes B4 to B3 and returns Peach’s A5 cat. That lets Peach play [cat E3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC3,cD2,cB5&pick=cE3). E3 moves D2 to C1 and clears Sage’s F2 kitten and F4 cat. Peach wins by move 71 against all 56 replies. We replayed 4,517,379 paths from E3. [D1](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC3,cD2,cB5&pick=cD1) and [D3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC3,cD2,cB5&pick=cD3) win too. Either one leaves Peach cats on D1 and D3, with 26 possible replies for Sage. The [longer D2 study](d2-long-replies.csv) uses D1 against B5.

Moving the attacking cat one square changes the defense. [Cat D3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC3&pick=cD3) separates Sage’s cats to B3 and F3. Here [only C4](d3-replies.csv) survives through move 63. After C4 neither side can force a win through move 69. Against D2 the very same C4 loses to D1 by move 69.

**The last defense to fall was C2.** Of Peach’s 54 moves, only [cat C3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC2&pick=cC3) wins by 71. C3 moves Sage’s C2 cat to C1 and sends Peach’s B4 and D4 cats to A5 and E5. [All 26 defenses](c3-replies.csv) lose. If Sage plays C4, Peach needs [E3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC2,cC3,cC4&pick=cE3). It returns the F2 kitten to Sage and pushes E2 to E1. Sage has 50 replies and Peach can beat them all.

**Pushing three cats to the edge nearly works.** [Peach’s cat D3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC2&pick=cD3) sends C2 to B1, E2 to F1 and E4 to F5. With D6, all four of Sage’s active cats are on the edge. Of [26 replies](c2-replies.csv), 24 lose immediately and C4 loses to D2 by move 57. Only C3 holds through move 71. [Peach’s B2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC2&pick=cB2) instead gives Sage a promotion on D2–E2–F2. C3 also holds through move 71 in this line. All 29 other replies lose by move 65. Both alternatives force a very specific reply. Cat C3 wins even with perfect defense.

**Two fast wins and one slow win.** In the [kitten C6 example](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cE6,kF6,cC3,cD3,g4,cE2&pick=cD4), Peach’s cat D4 on move 57 wins by move 67 against all 48 defenses. After Sage’s kitten C3, the earlier search favored E5 and ranked F1 third. [Cat F1 and cat D2](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cE6,kF6,cC3,cD3,g4,cE2,cD4,kC3&pick=cF1) both force a win within nine placements. The [longer check on E5](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kC6,cE6,kF6,cC3,cD3,g4,cE2,cD4,kC3&pick=cE5) found a third win. Of Sage’s 54 defenses, 50 lose immediately and three more lose by move 63. Only D5 holds out until move 75. D5 pushes Peach’s kitten off C6, letting Peach play it on B5 and win against all 52 replies. We checked 673,379 winning paths. The reviewer awards full credit for E5 and recommends the quicker F1. This proof starts at move 57. It does not establish the value of C6 at 51.

### What do the simulations measure?

[Compare six positions](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kF4&demo=Engine) or download the [simulation counts](replay-simulations.csv). Each initial choice has 18,432 continuations across all 12 × 12 playing styles with 128 matched tie-breaking seeds. Many trials repeat. Twenty-one choices plus two variants that prioritize keeping opposing adults on the quilt give 423,936 trials. Each ends at a win or after eight more placements. The example bots can miss a forced win.

| Peach at 51 | No cat available on Peach’s next turn | At least one Peach turn without a cat through eight | Sage won within eight | Peach won among finishes by 200 | Engine vs. engine |
|---|---:|---:|---:|---:|---|
| [Kitten E3](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kE3&demo=Engine) | 50.0% | 50.0% | 33.3% | 5,934 / 17,955 (33.0%) | Sage won at 54 |
| [Kitten F4](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kF4&demo=Engine) | 0.0% | 0.5% | 0.0% | 8,910 / 17,768 (50.1%) | Peach won at 69 |
| [Kitten C6](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kC6&demo=Engine) | 50.0% | 90.6% | 13.2% | 5,972 / 17,602 (33.9%) | Peach won at 67 |

The [longer test](reserve-continuations.csv) starts at the same position with the same styles and seeds. The personality bots take the first legal manual choice. At 200 placements 477 E3 trials, 664 F4 trials and 830 C6 trials were unfinished. The shorter tests use the simulator’s graduation order. These results show how often the different styles converted an opportunity. A win for Peach after E3 means Sage missed a forced win.

**Does F4 work against different opponents?** Holding Sage’s style fixed and pooling all 12 Peach styles, F4 beat C6 on finished-game win rate in eight of 12 groups. F4’s lowest rate was 37.5% against Graduate. C6 and E3 each had at least one group with no Peach wins. The average can hide a specific weakness. [Against Prevention](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kF4&demo=Engine&against=Prevention), C6 scored 57.6% and F4 scored 40.4%. These rates give F4 the best worst-case result among these three moves against this group of bots. They do not settle best play.

The last column shows one deterministic line per move from an earlier version of the search. After F4 the engine tried C3 for Sage, Peach replied D3 and eventually won on A2–B3–C4. The file also includes the engine playing each of the 12 styles from both seats. These 9,216 additional trials and the three engine mirrors bring the longer test to 64,515 continuations. Many seeds produce identical lines. The CSV counts distinct lines within each matchup. That earlier engine missed the win with B5 against C6 and the win with D2 against C3 after F4. The win rates are separate from the engine’s calibrated position estimates.

Growth counts increases in total adults **after** the initial move. Threats count opportunities to win on the next turn if left alone. A threat can still be blocked. On move 45, the pair measure tracks Sage’s original C5 and D5 cats until either returns to reserve. After D4, both stayed in play through eight further placements in 5.5% of normal simulations. When Peach prioritized keeping them there, that rose to 55.3%. Pushing cats onto the edge helps isolate them, but they can return quickly unless the follow-up protects that advantage.

A separate matched experiment used 24,000 reachable positions across rotated and reflected corners. In the reference orientation, the opponent occupied A2 and C2. D3 pushed C2 to B1, leaving a two-square diagonal. D2 instead pushed C2 to B2. No other piece moved. The engine no longer counts A2–B1 as an extendable pair. Each piece can still contribute to a different line.

| Opposing pieces | Immediate opportunity | A2–B1 | A2–B2 |
|---|---|---:|---:|
| Two kittens | Promote | 2,426 / 8,000 | 8,000 / 8,000 |
| Cat and kitten | Promote | 3,278 / 8,000 | 8,000 / 8,000 |
| Two cats | Win | 1,120 / 8,000 | 6,950 / 8,000 |

## What happened in 500 million training games?

Each row started 100 million games. Length counts placements, including the winning move. The last column counts unfinished games excluded from training and percentages. All the cutoffs here ended in repeating two-placement cycles.

| Population | Starter wins | Mean | Median | 95th percentile | Longest finish | Past 60 | Capped at 300 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Original | 51.82% | 51.5 | 51 | 72 | 134 | 21.91% | 0 |
| Improved | 52.69% | 44.1 | 43 | 62 | 135 | 6.14% | 330 |
| Round 1 | 52.60% | 44.5 | 44 | 62 | 141 | 6.00% | 609 |
| Round 2 | 52.60% | 44.1 | 43 | 61 | 136 | 5.63% | 706 |
| Round 3 | 52.60% | 44.3 | 44 | 61 | 133 | 5.82% | 658 |

These fast agents sampled up to five or six moves per turn. The original policies prioritized random moves, development, position, or a balance of factors. The improved players used a regression fit on the original population, checked open adult pairs for winning and blocking squares, and occasionally explored. In 280,000 cross-play games with openings repeated from both seats, improved policies won 153,777 of 160,000 games against originals. That 96.1% measures a difference in skill. It says little about who wins with equally skilled players.

A Bradley–Terry model placed the learned player with an extra development bonus first. Each subsequent round tested ten challengers, then retested the best on 10,000 new openings from both seats. The best challengers won 9,857, 9,962 and 9,959 of 20,000 games respectively. No challenger met the 10,200-win promotion threshold. Each new population still included the top challengers for training diversity. Increasing the number of games alone did not produce steady gains.

Checking all placements changed the picture. In a separate million-game test, the two players that both screened every move for a winning reply finished 249,448 of 250,000 games. Their median was 54 moves and 30.2% went past 60. Six random placements came first. In the matched six-candidate experiment, avoiding exposed adult pairs increased second-seat wins from 4,737 to 5,203 out of 10,000. Checking every placement for the same danger raised that to 9,984 against that sampled opponent.

## What to try over the board

Each comparison below used 8,000 reachable positions with both alternatives. We picked the highest-scoring eligible move within each category, then replayed matched continuations with the same random seeds. Each column is the win rate for the player choosing between A and B. The stronger continuation policy checked every placement and screened for immediate wins. The sampled one considered up to six. Paired trials with either side unfinished after another 160 moves were excluded.

| Choice A versus choice B | Sampled A / B | All placements A / B |
|---|---:|---:|
| Keep four opposing adults isolated vs eject one and leave three isolated | 62.5% / 64.1% | 57.4% / 60.7% |
| Keep four isolated vs leave an adjacent adult pair | 59.0% / 48.6% | 55.1% / 51.1% |
| Deny the next graduation vs graduate now while allowing a possible reply | 56.6% / 58.0% | 53.1% / 52.3% |
| Deny the next graduation vs let both players gain adults immediately | 57.9% / 49.5% | 53.8% / 47.9% |

For separation, the opponent owned exactly four adults, all on the quilt. Both candidate placements were adult cats with unchanged kitten layouts and no displacement of the mover's other adults. For graduation tests, a safe choice that both gained an adult and denied the opponent's promotion disqualified the board. Every comparison excluded immediate wins and options allowing immediate defeat. Placement location can still differ, so these are conditional comparisons. The small gap in the third row even changes direction. Check whether the opponent is guaranteed a promotion or merely has an opportunity.

## Playing styles and limits

The personalities follow distinct objectives with shared information, an approach inspired by [research on procedural personas](https://www.um.edu.mt/library/oar/bitstream/123456789/30983/1/Personas_versus_clones_for_player_decision_modelling_2014.pdf). They all take immediate wins, avoid an immediate winning reply when possible, and use a shared learned tie-breaker. Some are deliberately extreme. See the viewer for definitions.

[Player discussions of reserve management](https://www.reddit.com/r/boardgames/comments/12qmvch) inspired Reserve. [Preventive chess play](https://www.chess.com/article/view/prophylactic-play-1) and [playing for initiative](https://www.chess.com/article/view/initiative) suggested limiting enemy pairs and setting threats that require a response. [Switching strategic roles](https://magic.wizards.com/en/news/feature/role-assignment-2015-01-05) inspired Adaptive. All numerical results here come from Quiltfall simulations.

### Verifying the review

The final pass reviewed 3,302 decisions and 129,856 candidates in 64 games. It retained the preceding development build’s 33,122 proven outcomes and added 46. The comparison also covered 1,493 shared replay branches. Those gained 20 additional outcomes with no proof lost. Move Studio includes 2,064 precomputed continuations. Its combined strategy was checked against the game rules at 9,996,028 distinct positions.

In the earlier 64-game verification pass, reversing the two players preserved the top move and the value of every one of the 129,856 candidates after reversing perspective, within rounding error. Native and browser searches gave identical scores. We checked all 3,302 decisions, including 57 manual choices, through the server and in Move Studio. The two interfaces agreed on grades, suggested moves and forced results.

In the test of `8a1f83d` across the original 50 games we replayed 21,391 original forced results and all 627 added by the two additional passes with the full game rules, allowing every legal defense. These checks confirmed each winner within the stated placement limit. A shorter strategy sometimes exists. The bounds shown in the review are upper limits.

A fresh search missed a previously proved continuation at least once in 172 of the 1,000 mirror openings. We tested these lines from the preceding decision to the end, comparing offline play to the server’s analysis routine. Across 2,178 decisions the review retained the winner and awarded full credit for following the strategy. The offline player can use an exhaustive search to recover a lost reply. The server replays its bounded proof search.

We held out games 5, 10, 15 and every fifth game through 50 from formation training. In those ten games `8a1f83d` found 49 more forced outcomes across 20 of 490 decisions and 18,155 candidates. It changed one top recommendation. Across all 50 games the additional 627 outcomes affected 178 decisions, including 25 where the engine now proves a win for the side to move. It changed 13 first choices. The replay library and the nine extended examples overlap, so the ten held-out games give a better indication of what transfers to other positions. Games 51–62 were added after these checks. The matrix and the first reviewer comparison report the versions tested before the new lines from games 1 and 58 were added.

In the first 54 games, `8a1f83d` proved 25,496 results on 109,115 choices. The longer search retained all of them before adding the defense check. It established 26 more across 12 decisions and shortened 71 bounds. This included five new outcomes across two decisions in the ten held-out games. We verified all 97 changes through the full game rules, covering 2,709,018 winning paths. One top move changed, to a quicker win in game 19. We also independently replayed all 4,612 forced results from the initial searches in games 55–62. These covered 10,259,845 winning paths.

The defense examples include positions from games 30 and 45. The other eight games in the original holdout remain outside the training set. At that stage the two passes established 17 more outcomes in those eight games. Across all 62 games in the library, the first defense update preserved the 30,134 known results, added 170 and improved 13 limits. Rechecking alternative wins and their replies added 123 and improved 116 more. This brought the total to 30,427 proven results in 126,487 choices before carrying forward evidence from earlier moves. We independently replayed the 422 new or shorter proofs over 35,409,047 paths with the full game rules. The numbers describe search coverage. The paired games measure actual results.

**How the new checks changed those same boards.** Across the same 62 games the reply and reserve checks retained all 30,427 results, proved 1,680 more outcomes across 271 decisions, and shortened 180 winning lines. Of the new results 1,661 were losses and 19 were wins for the player choosing the move. Game 1 alone gained 22 proofs and three shorter lines. In the eight games still held out, the new checks proved 185 more outcomes and shortened 17 lines.

Games 63 and 64 added 981 proven results. In all 64 games the reviewer resolved 33,088 of 129,856 legal choices before using evidence from earlier turns. That includes 3,752 winning moves and 29,336 losses. The remaining 96,768 are estimates. These counts include the training positions and measure how much the engine can prove on this collection. They do not measure how often it will win on a new board.

We also compared top moves with the earlier three-placement search. Across games 2–50 the deeper search chose a verified win on 48 occasions when the earlier pick had no such proof. On 45 occasions the earlier pick allowed a verified loss and the new pick had no known refutation. An alternative with no proof can still be winning or losing. The engine’s paired matches above measure actual results.

### The original tournament

The original 12-style tournament included 264,000 games. Prevention won 32,775 of 43,606 completed games and beat every other style head-to-head. It discourages pairs before the opponent can form a threat. Strict Defense focuses on blocking upgrades. Center gives the central four squares absolute priority after immediate tactics. Center+ gives them a small bonus. In their direct matchup Center+ won 3,919 of 3,993 finishes. The Fork agent counts distinct future targets without proving they survive a reply.

In a separate 100,000-game Prevention mirror from the empty quilt, the first player won 56,728 of 99,304 finishes. The median was 68, the 95th percentile was 95 and the longest finish was 243. All 696 cutoffs showed repeated positions. With six random opening moves the first player won 57,123 of 99,505 finishes, with a median of 65 and a maximum of 181. The matrix uses a uniform 10,000-game subset per mirror, so its percentages differ slightly.

These are comparisons among specific policies, with no claim of perfect play. Fast simulations resolve ambiguous triples in a deterministic direction and square order, and retrieve the first eligible kitten on a full quilt. The production engine considers all legal graduation choices. Its matchups use the authoritative rules and let personality opponents take the first legal manual choice.

## Training and reproduction

The compact simulator uses two padded bitboards per player. Differential tests compare entire trajectories with the production rules, including features, reserves, graduation outcomes and winners. Each game contributes one position sampled from one of four stages. Folds 0–7 train the models, fold 8 selects by Brier score and fold 9 measures performance. Paired games in the exhaustive study stay together. Large traces and training files stay in ignored `target/` directories.

The shipped model uses about three million training and evaluation positions. Roughly one third each come from the original population, the four subsequent populations combined and the exhaustive-player experiment. Twelve signed inputs describe total adults, adults and kittens in play, which pieces remain available, center and edge occupation, extendable pairs, adult pairs, open pair ends, seven cats in play and initiative. Four additional inputs measure each side’s best immediate promotion and whether a win is available. Eight tanh units and a logistic output have no bias, giving complementary estimates under player reversal.

| Held-out evaluation on 299,557 positions | Winner accuracy | Brier score, lower is better |
|---|---:|---:|
| Adult count | 62.57% | 0.21590 |
| Earlier 12-input network | 67.53% | 0.20013 |
| Logistic regression with 16 inputs | 67.50% | 0.20017 |
| Selected 16-input network | 67.64% | 0.19937 |

Ties earn half credit. Accuracy ranges from 55.7% in the first quarter to 80.0% in the last quarter. In the 14,096 positions where the corner correction changed a pair count, Brier score fell from 0.18063 to 0.17816. In 112,173 positions with a possible promotion it fell from 0.18612 to 0.18472. These measure winner prediction before search. The in-game accuracy score measures the quality of a player’s choices.

Use Rust, Python 3 and NumPy. The study uses 16 workers and about 31 GiB of intermediate files. Run from the repository root in a fresh study directory tree. The examples never open the game database. The simulation reports below describe the engines at the time of each test. To reproduce the historical formation comparison, use revision `8a1f83d` for the simulation commands. Use the current revision for the extended proof examples, the two attack models, the engine row of the matrix and the current calibration check.

```sh
export VECLIB_MAXIMUM_THREADS=1
cargo test --locked --profile study --example cohort
cargo build --locked --profile study --example cohort
sim=target/study/examples/cohort
"$sim" 100000000
python3 scripts/train.py target/baseline-100000000
weights=target/baseline-100000000/logistic.json
"$sim" 100000000 "$weights"
python3 scripts/train.py target/improved-100000000
"$sim" 5000 "$weights" rank >target/pairings.txt
python3 scripts/rank.py target/pairings.txt
sh scripts/league.sh
"$sim" full 500000
python3 scripts/train.py target/exhaustive-500000
python3 scripts/mix.py
python3 scripts/train.py target/mixed
"$sim" rescore
python3 scripts/train.py target/layout
python3 scripts/validate.py
python3 scripts/lengths.py target/*-100000000
"$sim" cycles target/*-100000000
"$sim" 10000 target/improved-100000000/champ.json defend
"$sim" choices 500
"$sim" styles 2000 >target/styles-12.csv
python3 scripts/rank.py target/styles-12.csv 2000
"$sim" mirror 10000 >target/mirrors.log
"$sim" review 100 >target/final-review.log
"$sim" engine-mirror 1000 >target/engine-mirror.csv
"$sim" engine-mirror 1000 reset >target/engine-reset.csv
python3 scripts/strategies.py target/engine-reset.csv target/engine-mirror.csv >docs/strategy-comparison.csv
cargo run --locked --profile study --example paired -- 300 >target/formation-comparison.csv
cmp docs/formation-comparison.csv target/formation-comparison.csv
python3 scripts/matrix.py
"$sim" positions 128 >target/positions.csv
"$sim" positions 128 keep >target/retain.csv
python3 scripts/positions.py >docs/replay-simulations.csv
"$sim" reserves 128 >target/reserve-continuations.csv
cmp docs/reserve-continuations.csv target/reserve-continuations.csv
"$sim" corners 500 >target/corners.csv
"$sim" calibration 5000 >target/calibration.csv
python3 scripts/calibration.py target/calibration.csv
"$sim" calibration 5000 5000 >target/recheck.csv
python3 scripts/calibration.py --fixed 1.14 --bins target/reliability.csv target/recheck.csv
```

Build the current reviewer’s formation table and check the examples from Move Studio.

```sh
cargo build --locked --profile study --example proof
proof=target/study/examples/proof
mkdir -p target/teacher
"$proof" --sample >target/attacks.txt
"$proof" 44 15 cD4 >target/teacher/45-D4.json
"$proof" 50 13 kC3 cE1 >target/teacher/51-C3.json
"$proof" 50 15 kE6 cC6 >target/teacher/51-E6.json
"$proof" 50 11 kF4 cC4 cD3 >target/teacher/53-D3.json
"$proof" 50 11 kF4 cC4 cD4 >target/teacher/53-D4.json
"$proof" 50 15 kF4 cC4 cE5 >target/teacher/53-E5.json
"$proof" 52 15 cC3 >target/teacher/53-C3.json
"$proof" 54 13 cF2 >target/teacher/55-F2.json
"$proof" 57 11 cE2 cC2 >target/teacher/58-E2.json
split=tests/fixtures/separation.game
"$proof" --replay "$split" 47 17 cD3 >target/teacher/48-D3.json
"$proof" --replay "$split" 47 11 cD4 cD3 >target/teacher/48-D4.json
"$proof" --replay "$split" 47 13 cD1 cC2 >target/teacher/48-D1.json
"$proof" --replay "$split" 47 15 cE4 cC4 >target/teacher/48-E4.json
"$proof" 50 17 kC6 cE6 kF6 cC3 cD3 g4 cE2 cD4 kC3 cE5 >target/teacher/59-E5.json
"$proof" --defenses 50 16 kF4 cC3 cD2 >target/teacher/53-D2.json 2>target/d2-replies.csv
"$proof" --defenses 50 10 kF4 cC3 cD3 >target/53-D3-check.json 2>target/d3-replies.csv
cmp docs/d2-replies.csv target/d2-replies.csv
cmp docs/d3-replies.csv target/d3-replies.csv
python3 scripts/formations.py target/attacks.txt target/teacher/*.json >target/formations.bin
cmp src/analysis/formations.bin target/formations.bin
"$proof" --sample-defenses >target/defenses.txt
"$proof" --sample-attacks examples/proof/reserves.txt >target/reserves.txt
"$proof" --audit-attacks examples/proof/reserves.txt target/reserves.txt >target/verified.csv
cat target/defenses.txt target/reserves.txt >target/responses.txt
python3 -c 'print(21, *open("tests/fixtures/prevention.game").read().split()[:50], "kF4")' >target/f4.txt
"$proof" --audit-attacks target/f4.txt target/responses.txt
"$proof" --replay tests/fixtures/only-defense.game --defenses 60 12 cD3 cA4 >target/a4.json 2>target/a4-replies.csv
cmp docs/a4-replies.csv target/a4-replies.csv
"$proof" --join-defenses target/responses.txt >target/parents.txt
cat target/parents.txt >>target/responses.txt
python3 scripts/responses.py target/responses.txt >target/responses.bin
cmp src/analysis/responses.bin target/responses.bin
"$proof" --defenses 49 14 >target/move50.json 2>target/move50-short.csv
"$proof" --check 49 18 cC1
"$proof" --defenses 49 16 cC1 >target/c1.json 2>target/c1-replies.csv
"$proof" --defenses 50 18 kF4 cC2 cC3 >target/c3.json 2>target/c3-replies.csv
"$proof" 57 13 cE3 >target/58-E3.json
"$proof" --replay "$split" --check 47 15 cD3
"$proof" --check 40 12 kC5
"$proof" --check 40 12 cC5
"$proof" --check 50 3 kE3
head -1 tests/fixtures/replies.game >target/game63.game
tail -1 tests/fixtures/replies.game >target/game64.game
"$proof" --replay target/game63.game --check 22 13 kD3
"$proof" --replay target/game63.game --defenses 24 14 >target/63.json 2>target/first-cat-replies.csv
"$proof" --replay target/game64.game --defenses 49 14 >target/64.json 2>target/promotion-replies.csv
"$proof" --replay target/game64.game --check 49 13 cE3
"$proof" --check 50 16 kF4 cC3
for reply in cC2 cC3 cF3
do
  "$proof" --check-side 50 18 Sage kF4 "$reply"
  "$proof" --check-side 50 17 Peach kF4 "$reply"
done
"$proof" --check-side 50 18 Sage kC6 cB5
"$proof" --defenses 50 18 kC6 cB5 >target/b5.json 2>target/b5-replies.csv
cmp docs/b5-replies.csv target/b5-replies.csv
"$proof" --defenses 50 16 kC6 cB5 kF4 cA6 >target/a6.json 2>target/a6-replies.csv
cmp docs/a6-replies.csv target/a6-replies.csv
"$proof" --defenses 50 18 kF4 cF3 cC2 >target/f3.json 2>target/f3-replies.csv
cmp docs/f3-replies.csv target/f3-replies.csv
"$proof" 50 13 kC6 cC4 kA1 >target/53-A1.json
"$proof" 50 15 kC6 cB3 cC4 >target/53-C4.json
"$proof" 50 15 kC6 cC3 kD4 >target/53-D4.json
"$proof" --check 50 15 kF4 cC3 cD2 cB5
"$proof" --defenses 50 18 kF4 cC3 cD2 >target/d2full.json 2>target/d2full.csv
cmp docs/d2-long-replies.csv target/d2full.csv
"$proof" --defenses 50 18 kF4 cC2 cC3 >target/c3.json 2>target/c3-replies.csv
cmp docs/c3-replies.csv target/c3-replies.csv
"$proof" --defenses 50 16 kF4 cC2 cD3 >target/c2d3.json 2>target/c2d3.csv
"$proof" --defenses 50 12 kF4 cC2 cB2 >target/c2b2.json 2>target/c2b2.csv
"$proof" --check-side 50 17 Peach kF4 cC2 cB2 cC3
"$proof" --check-side 50 17 Peach kF4 cC2 cD3 cC3
"$proof" --check 50 15 kF4 cC3 cD3 cC4
"$proof" 50 11 kC6 cE6 kF6 cC3 cD3 g4 cE2 cD4 >target/57-D4.json
"$proof" 50 9 kC6 cE6 kF6 cC3 cD3 g4 cE2 cD4 kC3 cD2 >target/59-D2.json
"$proof" --check 50 14 kC6 cE6 kF6 cC3 cD3 g4 cE2 cD4 kC3 cE5
```

The new weights are written to `target/layout/neural.json`. The game embeds `src/value-v2.json`. Rebuild after adopting new weights or a new probability multiplier. The proof tool reads the Prevention fixture by default. Use `--replay PATH` first to choose another recording. Supply a count of recorded decisions, a bound including the last supplied placement, then the alternative moves. Recorded decisions include manual choices, which take no placements from the proof bound. It replays the strategy through the ordinary game rules, branching on all legal defenses. Its JSON maps positions to the winner, remaining placement bound and any required winning choice.

The F4 check uses the combined training samples as proposed moves. It starts from the actual position at move 51 and plays every defense with the full rules. A missing answer fails the audit. The 48 individual attacks covered 1,382 immediate choices and 147,243,335 winning paths. These paths can overlap. The join step certified 44 parent attacks before training. The example rows used to train the model are shorter, up to 19 placements. The separate check can join them into a 21-placement strategy. At the largest training bound the generator uses the shortest available attack after each defense to keep the resulting trees small.

The B5 study combines 23 short finishes with the A6 strategy after F4. The path count for F4 is the sum of the 50 rows in `a6-replies.csv`. This version takes 32,996 paths. The independently checked training strategy at B5 takes 37,755 paths with different winning replies. Both verify a win by move 70. The offline solver orders deeper searches by threats and reuses results from equivalent positions. Its B5 table and full strategy were byte identical to the earlier exhaustive search. In `--check-side`, a negative result rules out a forced win for the named side through that limit. The command explores all legal choices and can take several minutes for a long line.

The `--sample-defenses` run uses the nine rows in the defense table above, in order, followed by 36 positions after other winning moves and two more from games 63 and 64 and the short replies to F4. Each row begins with the placement limit followed by the actions leading to the position. To check the shared board in games 57 and 58 with the full rules, use `"$proof" --replay "$split" --defenses 46 18 >target/47.json 2>target/47.csv`. A blank answer means the defense holds within the limit.

The `--sample` run learns from the [40 recorded games](../examples/proof/games.txt) with the formation pass disabled. Keep the 15 teacher files separate from the extra tests. The example for E3 on move 58 is an independent check. The [paired comparison](../examples/paired.rs) switches the formation and final tactical passes on for one player at a time and reports both games for every opening. Its opening index starts at zero.

Use `--defenses` for a position where the defender places next. The tool tests each placement, including all graduation choices. It writes the successful strategies to standard output and a table of replies to standard error. The limit counts the defensive placement. The CSV counts only the placements that follow it. An empty result leaves that defense unresolved. The tool excludes the parent position from the training data.

Use `--check` to play the entire supplied line and check both players for a forced win within the given number of **further** placements, up to 21. Both sides returning false rules out a win in that time under best defense. It says nothing about a longer game. At the largest bounds even one board can take minutes or longer.
