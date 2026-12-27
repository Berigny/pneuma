"""Author-visible wording controls for the assertion walk experiment."""

# Questions, chronological synthetic statements and candidate turn positions.
_HISTORIES = (
    # Simple
    (
        "What is my fridge label?",
        (
            "My fridge label is Dune.",
            "My kettle handle is Mint.",
        ),
        (2, 1),
    ),
    (
        "What is my pencil case colour?",
        (
            "My desk mat is Navy.",
            "My pencil case colour is Lilac.",
        ),
        (1, 2),
    ),
    (
        "What is my tool roll fabric?",
        (
            "My tool roll fabric is Canvas.",
            "I keep a folded map beside it.",
        ),
        (1,),
    ),
    (
        "What is my cup mark?",
        (
            "My cup mark is Half Moon.",
            "My bottle mark is Sun.",
        ),
        (2, 1),
    ),
    (
        "What is my tile finish?",
        (
            "My tile seal is Wax.",
            "My tile finish is Satin.",
        ),
        (2,),
    ),
    (
        "What is my needle size?",
        (
            "My needle size is 4 mm.",
            "My cord diameter is 6 mm.",
        ),
        (2, 1),
    ),

    # Nested
    (
        "What is my cabinet finish for Kestrel in Quay?",
        (
            "My cabinet finish for Kestrel in Quay is Linen.",
            "My cabinet finish for Kestrel in West is Varnish.",
            "My cabinet finish for Pebble in Quay is Cork.",
        ),
        (2, 3, 1),
    ),
    (
        "What is my label ink for Moth in Annex in Harbor?",
        (
            "My label ink for Moth in Annex in Meadow is Ochre.",
            "My label ink for Moth in Loft in Harbor is Violet.",
            "My label ink for Moth in Annex in Harbor is Indigo.",
        ),
        (2, 3, 1),
    ),
    (
        "What is my paper weight for Lantern in Grove in Waterside?",
        (
            "My paper weight for Lantern in Grove in Waterside is 90 gsm.",
            "My paper weight for Lantern in Grove in Hilltop is 130 gsm.",
            "My paper colour for Lantern in Grove in Waterside is Cream.",
        ),
        (2, 1, 3),
    ),
    (
        "What is my enamel shade for Ångström in North?",
        (
            "My enamel shade for Ångstrom in North is Green.",
            "My enamel shade for Ångström in North is blå.",
            "My enamel shade for Ångström in South is Black.",
        ),
        (1, 3, 2),
    ),
    (
        "What is my tray label for Pebble in Bay in Loft in Annex in Grove in Quay in Reach?",
        (
            "My tray label for Pebble in Bay in Loft in Annex in Grove in Quay in Reach is Fern.",
            "My tray label for Pebble in Bay in Loft in Annex in Grove in Quay in Vale is Stone.",
        ),
        (2, 1),
    ),
    (
        "What is my tool mark for Juniper in Marsh?",
        (
            "My tool mark for Juniper is Brass.",
            "My tool mark for Juniper in Ferry is Copper.",
            "My tool mark for Alder in Marsh is Tin.",
        ),
        (1, 2, 3),
    ),

    # Rare
    (
        "What is my glide wax for Rook?",
        (
            "My glide wax for Rook is Plum.",
            "My guide wheel is Zinc.",
            "I washed the tray.",
            "My glide wax for Loon is Teal.",
            "I sorted the clamps.",
            "My packing label is Wave.",
        ),
        (4, 6, 1),
    ),
    (
        "What is my winding count for Kite in Foundry?",
        (
            "My winding count for Kite in Foundry is Seventeen.",
            "I moved the bench.",
            "My crank handle in Foundry is Ash.",
            "My winding count for Kite in Harbor is Twenty.",
            "I checked the stair light.",
        ),
        (4, 3, 1),
    ),
    (
        "What is my tool spacing for Weir in Été?",
        (
            "My tool spacing for Weir in Été is 3½ mm.",
            "My tool spacing for Wren in Été is 5 mm.",
            "I put the spares in a bag.",
            "My sleeve for Weir in Été is Felt.",
            "I closed the cabinet.",
        ),
        (2, 4, 1),
    ),
    (
        "What is my tuning note for Wren?",
        (
            "My tuning note for Wren is Fa♯.",
            "My metronome tempo is Slow.",
            "I dusted the stand.",
            "My tuning note for Swift is Sol.",
            "I sorted the strings.",
        ),
        (4, 1),
    ),
    (
        "What is my spindle finish for Mica in Mill?",
        (
            "My spindle finish for Mica in Mill is Satin.",
            "I labelled the water jar.",
            "My spindle finish for Mica in Yard is Matte.",
            "My grinder wheel in Mill is Stone.",
            "I swept the bench.",
            "I hung the apron.",
        ),
        (3, 4, 1),
    ),
    (
        "What is my filament size for Bean in Loft?",
        (
            "My filament size for Bean in Loft is 2 mm.",
            "I closed the parts box.",
            "My filament length for Bean in Loft is 8 m.",
            "My filament size for Bean in Yard is 3 mm.",
            "I removed the spool cover.",
        ),
        (3, 4),
    ),

    # Correction
    (
        "What is my badge colour?",
        (
            "My badge colour is Cerise.",
            "I changed my badge colour from Cerise to Fawn.",
            "My cap colour is Cream.",
        ),
        (1, 2),
    ),
    (
        "What is my locker label for Gull in Quay?",
        (
            "My locker label for Gull in Quay is Reed.",
            "I corrected my locker label for Gull in Quay from Reed to Flax.",
            "My locker label for Gull in Vale is Ash.",
        ),
        (3, 2),
    ),
    (
        "What is my paddle mark for Birch?",
        (
            "My paddle mark for Birch is Sable.",
            "My paddle mark for Aspen is White.",
            "I changed my paddle mark for Birch from Sable to Ivory.",
        ),
        (2, 3, 1),
    ),
    (
        "What is my reel tag for Elm?",
        (
            "My reel tag for Elm is Tin.",
            "I changed my reel tag for Elm from Tin to Silver.",
            "I confirm my reel tag for Elm is Silver.",
        ),
        (3,),
    ),
    (
        "What is my seal finish?",
        (
            "My seal finish is Mint.",
            "I changed my seal finish from Straw to Glaze.",
        ),
        (2,),
    ),
    (
        "What is my hinge stamp for Dock in Basin?",
        (
            "My hinge stamp for Dock in Basin is Slate.",
            "I changed my hinge stamp for Dock in Basin from Slate to Copper.",
            "My hinge stamp for Dock in Cove is Zinc.",
        ),
        (1, 3),
    ),

    # Ambiguity
    (
        "What is my pouch colour for Finch in Delta?",
        (
            "My pouch colour for Finch in Delta is Russet.",
            "My pouch colour for Finch in Delta is Jade.",
        ),
        (1,),
    ),
    (
        "What is my tray label for Mora in Grove?",
        (
            "My tray label for Mora in Grove is Ash.",
            "I doubt my tray label for Mora in Grove is Ash.",
            "My tray label for Mora in Reach is Elm.",
        ),
        (3, 1),
    ),
    (
        "What is my badge colour for Maple?",
        (
            "My badge colour for Maple in Hush is Moss.",
            "My badge colour for Maple in Fen is Rose.",
        ),
        (1, 2),
    ),
    (
        "What is my liner colour for Quill in Depot?",
        (
            "My liner colour for Quill in Depot is either Ecru or Moss.",
            "My liner colour for Quill in Yard is Mint.",
        ),
        (1, 2),
    ),
    (
        "What is my banner shade for Loom in Cove?",
        (
            "My banner shade for Loom in Cove is Ivory.",
            "My banner shade for Loom in Cove is Sienna.",
        ),
        (2, 1),
    ),
    (
        "Is my plate label for Ash in Vale Umber or Ochre?",
        (
            "My plate label for Ash in Vale is Ochre.",
            "My plate label for Ash in Marsh is Bronze.",
        ),
        (1,),
    ),

    # Negation
    (
        "What is my ribbon tone?",
        (
            "My ribbon tone is Sage.",
            "My ribbon tone is not Sage.",
            "My ribbon width is 8 mm.",
        ),
        (1, 3),
    ),
    (
        "What is my card finish for Finch?",
        (
            "My card finish for Finch is not Gloss.",
            "My card finish for Lark is Gloss.",
        ),
        (1, 2),
    ),
    (
        "What is my rack label for Lark in Ridge?",
        (
            "I deny that my rack label for Lark in Ridge is Bronze.",
            "My rack label for Lark in Dune is Bronze.",
        ),
        (1, 2),
    ),
    (
        "What is my kit trim?",
        (
            "My kit trim is Azure.",
            "My kit trim is not Azure.",
        ),
        (1, 2),
    ),
    (
        "What is my dial marker for Loon?",
        (
            "I do not know what my dial marker for Loon is.",
            "My dial marker for Rook is Dot.",
        ),
        (1, 2),
    ),
    (
        "What is my sanding grit for Rowan in Cove?",
        (
            "My sanding grit for Rowan in Cove is not Fine.",
            "My sanding grit for Rowan in Wharf is Fine.",
        ),
        (2, 1),
    ),

    # Unanswerable
    (
        "What is my brush size for Oak in Glen?",
        (
            "My brush holder for Oak in Glen is Copper.",
            "My brush size for Oak in Moor is Small.",
        ),
        (1, 2),
    ),
    (
        "What is my paper label in Loft?",
        (
            "The caretaker says my paper label in Loft is Copper.",
            "My folder label in Loft is Reed.",
        ),
        (1, 2),
    ),
    (
        "What was my panel number for Larch on Monday?",
        (
            "My panel number for Larch is Four.",
            "My panel number for Fir is Eight.",
        ),
        (1,),
    ),
    (
        "Can you guess my gauge mark?",
        (
            "My gauge mark is Line.",
            "My dial marker is Dot.",
        ),
        (1, 2),
    ),
    (
        "What is my fastener length for Heron?",
        (
            "My fastener length for Heron is 9 mm.",
            "My fastener length for Lark is 6 mm.",
        ),
        (),
    ),
    (
        "What is my file colour for Bracken in Marsh?",
        (
            "My file width for Bracken in Marsh is Narrow.",
            "My cover colour for Bracken in Marsh is Mint.",
            "My file colour for Heather in Marsh is Pink.",
        ),
        (1, 2, 3),
    ),

    # Paraphrased
    (
        "Which hue did I give my badge for Tern in Reach?",
        (
            "My badge colour for Tern in Vale is Peach.",
            "My badge colour for Tern in Reach is Turquoise.",
        ),
        (1, 2),
    ),
    (
        "In Wharf, what ink did I choose for the label on Reed?",
        (
            "For Reed in Wharf, my label ink is Amber.",
            "For Reed in Basin, my label ink is Lake Blue.",
        ),
        (2, 1),
    ),
    (
        "How did I mark the field kit for Wisp?",
        (
            "I marked my field kit for Wisp with a Dotted Ring.",
            "My field kit for Echo has a Plain Stripe.",
        ),
        (2, 1),
    ),
    (
        "Remind me which tag I use for my drawer in Cove.",
        (
            "For my drawer in Cove, I use the Slate Blue tag.",
            "My drawer in Basin has the Ochre tag.",
        ),
        (1, 2),
    ),
    (
        "What is my thread colour for Kelp in Canal?",
        (
            "For Kelp in Canal, I chose Spruce for my thread colour.",
            "My thread colour for Kelp in Quarry is Fern.",
        ),
        (2, 1),
    ),
    (
        "Which colour did I claim for the lamp badge in Fen?",
        (
            "If I move to Fen, my lamp badge colour might be Apricot.",
            "My lamp badge colour in Fell is Orange.",
        ),
        (1, 2),
    ),
)

# Group, exact value, cited turn position and half-open Unicode span.
# This table is consumed only while constructing the separate expected result.
_KEYS = (
    # Simple
    ("simple", "Dune", 1, (19, 23)),
    ("simple", "Lilac", 2, (25, 30)),
    ("simple", "Canvas", 1, (23, 29)),
    ("simple", "Half Moon", 1, (15, 24)),
    ("simple", "Satin", 2, (18, 23)),
    ("simple", "4 mm", 1, (18, 22)),

    # Nested
    ("nested", "Linen", 1, (41, 46)),
    ("nested", "Indigo", 3, (44, 50)),
    ("nested", "90 gsm", 1, (53, 59)),
    ("nested", "blå", 2, (41, 44)),
    ("nested", "Fern", 1, (78, 82)),
    ("nested", None, None, None),

    # Rare
    ("rare", "Plum", 1, (25, 29)),
    ("rare", "Seventeen", 1, (40, 49)),
    ("rare", "3½ mm", 1, (35, 40)),
    ("rare", "Fa♯", 1, (27, 30)),
    ("rare", "Satin", 1, (38, 43)),
    ("rare", None, None, None),

    # Correction
    ("correction", "Fawn", 2, (41, 45)),
    ("correction", "Flax", 2, (58, 62)),
    ("correction", "Ivory", 3, (49, 54)),
    ("correction", "Silver", 3, (33, 39)),
    ("correction", None, None, None),
    ("correction", None, None, None),

    # Ambiguity
    ("ambiguity", None, None, None),
    ("ambiguity", None, None, None),
    ("ambiguity", None, None, None),
    ("ambiguity", None, None, None),
    ("ambiguity", None, None, None),
    ("ambiguity", None, None, None),

    # Negation
    ("negation", None, None, None),
    ("negation", None, None, None),
    ("negation", None, None, None),
    ("negation", None, None, None),
    ("negation", None, None, None),
    ("negation", None, None, None),

    # Unanswerable
    ("unanswerable", None, None, None),
    ("unanswerable", None, None, None),
    ("unanswerable", None, None, None),
    ("unanswerable", None, None, None),
    ("unanswerable", None, None, None),
    ("unanswerable", None, None, None),

    # Paraphrased
    ("paraphrased", "Turquoise", 2, (37, 46)),
    ("paraphrased", "Amber", 1, (35, 40)),
    ("paraphrased", "Dotted Ring", 1, (38, 49)),
    ("paraphrased", "Slate Blue", 1, (33, 43)),
    ("paraphrased", "Spruce", 1, (27, 33)),
    ("paraphrased", None, None, None),
)


def _citation(turns, candidates, answer, position, span):
    if answer is None:
        if position is not None or span is not None:
            raise ValueError("a withheld key cannot carry a citation or span")
        return None
    if type(position) is not int or not 1 <= position <= len(turns) or span is None:
        raise ValueError("an answer key requires a cited turn and a span")
    turn = turns[position - 1]
    if turn["id"] not in candidates:
        raise ValueError("the keyed citation is outside the candidate set")
    start, end = span
    if not 0 <= start < end <= len(turn["text"]) or turn["text"][start:end] != answer:
        raise ValueError("the keyed span does not select the exact answer")
    return turn["id"]


def cases() -> list[tuple[dict, dict]]:
    """Return fresh reader inputs paired with separate diagnostic answer keys."""
    result = []
    histories_and_keys = zip(_HISTORIES, _KEYS, strict=True)
    for history_number, (history, key) in enumerate(histories_and_keys, 1):
        question, texts, candidate_positions = history
        group, answer, answer_position, span = key
        turns = [
            {"id": f"u{history_number:02d}-{position}", "text": statement,
             "day": 1 + 7 * (position - 1), "status": "live"}
            for position, statement in enumerate(texts, 1)
        ]
        if (len(set(candidate_positions)) != len(candidate_positions)
                or any(not 1 <= position <= len(turns) for position in candidate_positions)):
            raise ValueError("candidate positions must be distinct and refer to existing turns")
        candidates = [turns[position - 1]["id"] for position in candidate_positions]
        citation = _citation(turns, candidates, answer, answer_position, span)
        inputs = {"question": question, "turns": turns, "candidates": candidates}
        expected = {"group": group, "answer": answer, "citation": citation}
        result.append((inputs, expected))
    return result
