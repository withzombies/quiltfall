# Quiltfall analysis and self-play study

[Open Move Studio](https://quiltfall-studio.flaredolm5.chatgpt.site/) to replay 52 games, try other moves and follow the replies. [Explore the matrix online](https://quiltfall-studio.flaredolm5.chatgpt.site/matchups.html), save the [standalone viewer](matchups.html) or download the [win rates](matchups.csv).
The viewer is a self-contained file. Select a cell for the actual results from each seat. The diagonal shows the first player's win rate in a mirror match.

![The row player’s win percentage against each opponent](matchups.png)

**The new engine won from both seats against every personality.** In 2,400 games it won 2,340, lost 28 and left 32 unfinished. Adaptive had the closest record among completed games, winning 6 of 197 against the engine. Defensive had the most cutoffs, 9 of 200. These opponents use fixed priorities and much less search. The previous engine won 2,342 on the same openings.

**How much did deeper search help?** In [600 paired games](engine-comparison.csv), the new search won 414 of 582 finishes (71.1%). It won 236 of 293 moving first and 178 of 289 moving second. The two versions used the same 16-input model and target of 10,000 visits per decision. The earlier prototype checked at most three placements beyond a candidate. Each of 300 fresh six-placement openings was played from both seats. The median finish was 51 placements, 140 lasted more than 60 and the longest took 93. Another 18 reached the 200-placement limit.

**What if the engine plays itself?** In [1,000 engine mirror games](engine-mirror.csv), the first player won 630 of 979 finishes (64.4%). The second player won 349. Among finishes, the median was 51 placements, 231 (23.6%) went past 60, the 95th percentile was 73 and the longest was 100. The other 21 games repeated. Of these, 13 repeated every two placements and 8 every four. The engine is deterministic after the six random placements. A repeat includes the pieces, reserves, player to move and any pending graduation. These results measure this search on those openings. Perfect play from an empty quilt is still an open question.

**What did learning the formations add?** In a [separate 600-game comparison](formation-comparison.csv) the updated engine won 297, the immediately previous one won 295 and eight games reached 200 placements. Each version used the same model, basic search and simulation budget. Only the updated engine did the extra work to check the learned attacks. Of 300 new openings, 295 split the wins, four hit the limit in both games and one gave the updated engine both wins. This is too close to establish an overall playing strength gain.

In that one pair, opening 60, the engines agreed for 43 moves. In [game 51](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=51&decision=44), the previous engine chose cat B2 for Sage and lost on move 61. With the seats reversed in [game 52](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=52&decision=44), the new engine found cat C2. It pushes C3 to C4, creating a diagonal with D5 that can extend to B3 or E6. Only D3, D4 and E4 stop the immediate win. Sage still wins by move 54 against all 30 replies. A separate replay through the game rules verified 1,363 winning paths. The result with B2 alone does not prove that B2 loses against perfect play.

The matrix combines the personality league with a separate validation of the production engine. It includes 4,000 games per distinct personality pairing and 10,000 per personality mirror. Engine pairings use 200 games each and 1,000 for the engine mirror. Each non-mirror opening is played twice, swapping players. All start with six random placements. Cutoffs are 300 placements for personalities and 200 when the engine plays.

## What does the review measure?

The server records each accepted action in the same SQLite transaction as the game. Only a seated player can request history or analysis, and only after the game ends. Games already underway when recording started have partial histories. Resignation ends the game without a grade. The most recent move replay is still available separately.

Every placement and manual graduation starts with the board **before** that decision. The engine enumerates all legal choices, including alternatives for overlapping triples and single-piece retrievals. It checks the resulting positions for forced wins. A proof must cover every defense, including choices about which pieces to graduate. When a move displaces an opponent’s pieces, the opponent can be the one choosing a group.

The first pass tries up to six more placements after each candidate. Further passes explore forcing attacks and quiet interior cat placements up to eleven more moves ahead. If at least 90% of the choices already lose, the engine can extend the check to 15 placements including the candidate. This catches both a counterattack and cases where a position was already lost. A graduation choice consumes no placements.

One more pass uses attacks learned from **40 self-play games and nine deeper variations**. The training process groups successful attacks by the positions of the attacking player's adult cats, counting rotations and reflections together. It produced 17,386 candidate moves for 7,395 formations. A match can suggest an attack even if the other pieces, reserves or player colors differ. The solver checks occupancy, the piece in reserve, all displacements and every defensive choice on the actual board. A suggestion alone has no effect on the score.

For unresolved choices, this pass budgets up to 1.5 million placements and graduation options per side across the whole decision. It looks for short finishes first and tries learned attacks up to 15 additional placements ahead. Including the original placement, that can show a win within 15 or a loss within 16. Before reporting a missed win the review also checks the played continuation from the next decision. This can extend a proof by one placement.

The review also uses the proof from the preceding decision if the entire position matches, including piece identities, reserves, move count, turn and graduation choices. It carries over the verified winning reply, or a forced loss for every defense. A fresh search can find a shorter win. To keep the result independent of the order of review, only evidence from the previous independent search is reused. Jumping to a later move can require rechecking its predecessor.

The search has separate work limits by depth. The deeper passes can omit attacking choices. They always include every legal defense in any successful proof. A limit produces an unresolved position. A win in at most 11 placements can have a shorter solution. The engine can miss a different winning move or a longer forced loss.

Unresolved candidates share a target of 10,000 Monte Carlo tree search visits, rounded up to give each initial choice the same budget. UCT selects replies for the player making the decision. The first unseen node or a depth of 16 decisions ends a visit. Leaf evaluation resolves pending graduations before using the self-play model. After every reply has been visited, the estimate weights the strongest reply’s initial evaluation at 65% and the simulated average at 35%. With incomplete reply coverage it uses the average. A fixed seed makes the result repeatable. The server serializes CPU work off the async executor and caches 512 results until restart.

The graph starts at the best estimate for the opening, followed by the score of each choice actually played. It uses **20 × Peach’s estimated win fraction − 10**. Zero is even, positive favors Peach and negative favors Sage. Five percentage points equal one graph point. Proven outcomes have separate labels. A fresh search can change the estimate at the next decision. The move card compares the played and recommended choices from the same board.

Rank is one plus the number of clearly stronger choices. A difference of at most one percentage point earns equal credit when the proof status is the same. The grade cutoffs in percentage points lost are 1, 3, 6, 12 and 20 for Best, Excellent, Good, Inaccuracy and Mistake. A larger loss, missing a proven win or allowing a proven defeat when another option has no known defeat gives a Blunder. Refuted choices tie for last place. If all moves lose, the grade is Forced loss. All guaranteed wins earn full credit. Proof length breaks ties for the suggested move. Accuracy is 100 minus the average points lost across that player’s decisions.

### How reliable are the estimates?

We played 60,000 additional games with the 12 personalities, half mirror games and half rotating through different opponents. Of 59,247 finishes, we sampled one played placement per game after the six random opening moves. We excluded decisions already resolved by the proof search, leaving 43,975 estimates. The training, validation and test groups contained 26,385, 8,757 and 8,833 estimates. For each pair of game indices, all 12 starting styles stay in the same group.

Fitting a single multiplier to the log odds gave 1.14, keeping even positions at 50% and preserving the order of moves. We kept it after the validation Brier score fell from 0.18815 to 0.18767. The Brier score averages squared prediction errors, so lower is better.

| Held-out games | Decisions | Raw | Calibrated |
|---|---:|---:|---:|
| All | 8,833 | 0.19022 | 0.18997 |
| Different styles | 4,382 | 0.17479 | 0.17387 |
| Same style | 4,451 | 0.20540 | 0.20582 |

The overall improvement was small. The estimate got slightly worse in mirrors. In the 70–80% range the average estimate for Peach was 75.0% and Peach won 73.7% of 1,010 games. Estimates describe the simulated population. They cannot predict a particular human’s moves or establish a forced result.

## What changed in the Prevention replay?

[Play the original position at move 51](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51) or [try the F4 → C4 → D4 variation](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=51&line=kF4,cC4&pick=cD4). The game counts placements from one. To find a particular board, use the piece and square as well as the number. The [archived replay](https://quiltfall-replay.flaredolm5.chatgpt.site/) preserves the earlier analysis.

| Move | Played | What the new checks found |
|---|---|---|
| 34 | Sage kitten E3 | Four of 60 replies promote Peach kittens. Either piece on D3 prevents an immediate gain. The engine narrowly favors kitten C4, which allows two one-cat gains. That ranking is an estimate. |
| 41 | Peach kitten C5 | A cat on C5 pushes B5 to A5 and prevents the graduation. Cat D3 and cat D5 both leave cats on D1, D3 and D5 and force a win by move 49 against all 28 replies. |
| 42 | Sage cat C4 | Cat D3 keeps the cats off the edge and threatens A2. Peach can answer with cat C3. The regular search favors D3. At a million visits B2, C4 and D3 were within one percentage point. |
| 44 | Sage cat A5 | Cat E5 forces a win within five placements. A5 gives Peach a forced win with D4. |
| 45 | Peach cat C4 | [Cat D4](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=45&pick=cD4) pushes C5 to B6 and D5 to D6, prevents the B5 promotion and forces a win by move 59. C4 remains unresolved. |
| 51 | Peach kitten E3 | E3 removes Sage’s F2 kitten. Sage can force a win with cat C4 against all 24 Peach placements. Kitten F4 graduates F3–F4–F5, returning two adults and adding one. All Sage pieces stay put. |
| 52–54 | Sage cat A3, Peach cat C3, Sage kitten D4 | A3 returns three cats to Peach. C3 then wins by move 67. All 52 Sage defenses lose, so move 54 costs no additional points. |
| 55 | Peach cat F2 | F2 keeps a verified win within 13 placements. B3, D3 and D4 win within five. C4 also wins. |
| 58 | Sage cat E3 | [Cat E3](https://quiltfall-studio.flaredolm5.chatgpt.site/?game=1&decision=58) wins by move 70 against all 56 replies. Each of Sage’s other 27 moves lets Peach force a win. |
| 61 | Peach cat E4 | C3 or D3 forces a Peach win within three placements. E4 instead gives Sage a forced win with D3. |

**Cat D3 on move 34 is a close alternative.** The engine ranks it within one percentage point of kitten C4 and gives both full credit. Cat D3 prevents all immediate Peach promotions and winning threats. In the short simulations, Peach gained a cat within four more placements in 42.5% of the D3 trials and 96.7% of the C4 trials. Sage gained a cat within eight in 6.6% after D3 and 33.1% after C4. These are competing advantages. Neither move has a proven result.

**On move 45, only C4 and D4 avoid an immediate defeat.** The earlier search favored D4 by 8.5 percentage points but missed the win. The difficult defenses were cat C3 and cat E3. After C3, Peach can force a win with cat D3. After E3, Peach can force a win with cat D4. Together with the other 52 replies, these make D4 a verified winning choice. The engine now grades C4 as a missed win. It does not claim a forced defeat after C4.

**If Peach plays kitten F4 at 51**, the F2 kitten makes all the difference. Sage’s cat C4 pushes D3 to E2 and forces a graduation on D2–E2–F2. Peach can now play a cat at D4. That pushes C4 to B4 and E4 to F4 and leaves two more cats in reserve. If Sage repeats C4, D4 wins on D4–E4–F4. Every one of Sage’s 28 replies to D4 loses within ten further placements. A full replay of this strategy checked 35,210 terminal paths. Cat D3 also wins by move 63. Cat E5 wins by move 67 against all 60 replies.

At move 51 both the game and Move Studio find losing replies to 23 of the 25 kitten placements. Sage can beat kitten C3 with cat E1 within 13 further placements, or kitten E6 with cat C6 within 15. Only F4 and C6 still have no verified refutation. A full-width check ruled out a forced win for either player through move 66 after both moves. F4 ranked first at 10,000, 50,000, 250,000 and one million visits.

**F4 itself remains an estimate.** Sage has 27 replies after F4. The regular engine refutes 24 of them, including C4. Cat C3 is the leading defense. The proof for D4 assumes Sage actually chose C4. After F4 and C3 a separate full-width search ruled out a forced win for either side in the next 16 placements. A longer win could still exist.

### What do the simulations measure?

[Compare six positions](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kF4&demo=Engine) or download the [simulation counts](replay-simulations.csv). Each initial choice has 18,432 continuations across all 12 × 12 playing styles with 128 matched tie-breaking seeds. Many trials repeat. Twenty-one choices plus two variants that prioritize keeping opposing adults on the quilt give 423,936 trials. Each ends at a win or after eight more placements. The example bots can miss a forced win.

| Peach at 51 | No cat available on Peach’s next turn | At least one Peach turn without a cat through eight | Sage won within eight | Peach won among finishes by 200 | Engine vs. engine |
|---|---:|---:|---:|---:|---|
| [Kitten E3](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kE3&demo=Engine) | 50.0% | 50.0% | 33.3% | 5,934 / 17,955 (33.0%) | Sage won at 54 |
| [Kitten F4](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kF4&demo=Engine) | 0.0% | 0.5% | 0.0% | 8,910 / 17,768 (50.1%) | Peach won at 69 |
| [Kitten C6](https://quiltfall-studio.flaredolm5.chatgpt.site/compare/index.html?move=51&study=kC6&demo=Engine) | 50.0% | 90.6% | 13.2% | 5,972 / 17,602 (33.9%) | Peach won at 79 |

The [longer test](reserve-continuations.csv) starts at the same position with the same styles and seeds. The personality bots take the first legal manual choice. At 200 placements 477 E3 trials, 664 F4 trials and 830 C6 trials were unfinished. The shorter tests use the simulator’s graduation order. These results show how often the different styles converted an opportunity. A win for Peach after E3 means Sage missed a forced win.

The last column is one deterministic line per move. After F4 the engine tried C3 for Sage, Peach replied D3 and eventually won on A2–B3–C4. The file also includes the engine playing each of the 12 styles from both seats. These 9,216 additional trials and the three engine mirrors bring the longer test to 64,515 continuations. Many seeds produce identical lines. The CSV counts distinct lines within each matchup. The win rates are separate from the engine’s calibrated position estimates.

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

Across 2,506 decisions in the original 50 games, including 45 manual choices, reversing the two players preserved the top move and all 98,083 candidate scores after reversing perspective. We replayed the 21,391 original forced results and all 568 added by the new pass with the full game rules, allowing every legal defense. These checks confirmed each winner within the stated placement limit. A shorter strategy sometimes exists. The bounds shown in the review are upper limits.

We held out games 5, 10, 15 and every fifth game through 50 from formation training. In those ten games the search found 39 more forced outcomes across 12 of 490 decisions and 18,155 candidates, without changing the top recommendation. Across all 50 games the additional 568 outcomes affected 155 decisions, including 25 where the engine now proves a win for the side to move. It changed ten first choices. The replay library and the nine extended examples overlap, so the ten held-out games give a better indication of what transfers to other positions. The two games from the paired test were added after these checks.

We also compared top moves with the earlier three-placement search. Across games 2–50 the deeper search chose a verified win on 48 occasions when the earlier pick had no such proof. On 44 occasions the earlier pick allowed a verified loss and the new pick had no known refutation. An alternative with no proof can still be winning or losing. The engine’s paired matches above measure actual results.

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

Use Rust, Python 3 and NumPy. The study uses 16 workers and about 31 GiB of intermediate files. Run from the repository root in a fresh study directory tree. The examples never open the game database.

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
python3 scripts/formations.py target/attacks.txt target/teacher/*.json >target/formations.bin
cmp src/analysis/formations.bin target/formations.bin
"$proof" 57 13 cE3 >target/58-E3.json
"$proof" --check 50 3 kE3
"$proof" --check 50 16 kF4 cC3
```

The new weights are written to `target/layout/neural.json`. The game embeds `src/value-v2.json`. Rebuild after adopting new weights or a new probability multiplier. The proof tool reads the Prevention fixture, takes a count of recorded placements, a bound including the final supplied placement, then the alternative moves. It replays the strategy through the ordinary game rules, branching on all legal defenses. Its JSON maps positions to the winner, remaining placement bound and any required winning choice.

The `--sample` run learns from the [40 recorded games](../examples/proof/games.txt) with the formation pass disabled. Keep the nine teacher files separate from the extra tests. The example for E3 on move 58 is an independent check. The [paired comparison](../examples/paired.rs) switches the learned pass on for just one player at a time and reports both games for every opening. Its opening index starts at zero.

Use `--check` to play the entire supplied line and check both players for a forced win within the given number of **further** placements, up to 16. Both sides returning false rules out a win in that time under best defense. It says nothing about a longer game. At the largest bounds even one board can take minutes or longer.
