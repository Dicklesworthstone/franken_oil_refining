# RC-42: the month's books

The months were played by commit `84a6af407b4246a05a2804a29aa62419741fccf9`, a draft of the landed one, `ef4c6b0b2a02a80e93b99dc8b1f68901bcdd7256`, which ran the tests. What differs between the two stands in `evidence/RC-39/landed.txt`. x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| Every entry adds up to nothing, and nobody outside writes a leg | `test_bd_125.txt`: `a_month_closes_by_tank_and_to_the_cent` looks at each entry. `second.py` adds up every printed leg of 25 real months. The journal takes movements only and makes the legs itself |
| Sent twice changes nothing, what cannot be is refused | `a_movement_that_is_sent_twice_is_journaled_once`, `what_cannot_be_leaves_the_books_as_they_were` |
| Taken back in another order, nothing is left behind | `whatever_the_order_no_cent_is_left_behind`: dice draw 1,000 orders. In 749 of them a tank would have run short on the way, and the ledger refused there. The other 251 were taken back to the end, 174 of them with a cent under way, and every account stood where it had stood. `what_is_taken_back_leaves_no_cent_behind`, `a_cent_between_two_movements_goes_back_to_where_it_came_from` |
| Ten thousand small sales, rounded once | `ten_thousand_small_sales_do_not_pile_up_their_rounding` |
| A month journaled from ships, runs and sales alone | `books.txt`, `sealed_books.txt`: 20 months without and 5 with a sealed catalyst, every tank to the femtogram that the world holds, and the money within 83 cents a month, where 165 to 196 movements have a price |
| A sale left out shows as oil missing from its tank | `test_refinery_month.txt`: `a_sale_that_nobody_booked_is_missing_from_its_tank` |
| Contracts, NS-10, bridge plan, CHANGELOG | in the commit named above |

## Two programs, one answer

`second.py` shares no code with FORL. It reads the printed entries, checks that each comes to nothing in cents and in femtograms, adds the accounts up, and holds them against the closing line. The prices stand in
it a second time. Over 20 months without and 5 with a sealed catalyst, 11644 entries in all, nothing is apart.

The month itself reckons its earnings in another way: from what it bought, sold and has left, without a book. The two differ by at most 83 cents in a month, because the journal rounds each priced movement to a
cent and the month does not.

## What was found on the way

- The first draft's `head` left the opening out, so two books that began with different tanks had the same one. An own second look found it before anybody else read the code. The opening is part of it now.
- An independent reader who had not written the code read it and ported the journal to Python. The second draft promised that every account stands where it stood when every entry is taken back. The reader took ten
  entries back in 20,000 random orders: 4,947 could be done, and in 1,665 of those a cent was left between two causes. The test had tried a single order, one in which this does not happen. Such a cent has a cause
  of its own now, `Rounding`, which is empty again at the end; `whatever_the_order_no_cent_is_left_behind` tries a thousand orders. The reader also found a sum that could overflow, and three sentences in the
  contracts that promised too much. All are mended.

## What the books do not do

- They are not BD-125. There are no lots, no owners, no taxes, no month that stays open, and nothing is kept on a disk. BD-125 stays open.
- They cannot tell whether a movement really happened. A ship that was never booked is found only because its oil is missing or left over in a tank that the world measured.
- Nobody signs them. `head` shows that two journals are the same, and not who wrote them.
- Tanks are valued at the usual prices, as in the rest of the month. That is a rule of this game and no accounting standard.
