"""Fixed synthetic work and language probes. The worker never imports this file."""


def panel(natural=False):
    turns, keys = [], {}
    phase = 0

    def say(text):
        turns.append((phase, text))
        return len(turns) - 1

    def ask(group, text, answer=None, source=None, *, alt=None):
        pos = say(alt if natural and alt else text)
        keys[pos] = dict(group=group, answer=answer, citation=source)

    # A plans a small print run. Two labels only occur once before their probes.
    seal = say("My seal code for Swift in Library is Garnet.")
    dye = say("My thread colour for Teal in Studio is Fern.")
    paper = say("My paper colour for Kite in Loft is Ivory.")
    style = say("My preferred finish for Finch in Loft is Gloss.")
    decision = say("My binding choice for Osprey in Loft is Spiral.")
    step = say("My task step for Wren in Loft is Cutting.")
    say("My tray shape for Robin in Shed is Oval.")
    ask("fact", "What is my paper colour for Kite in Loft?", "Ivory", paper,
        alt="Which colour is my paper for Kite in Loft?")
    # Similar unrelated material between the one-off source and retrieval.
    for tag in ("Swan", "Crane", "Emu", "Hawk", "Lark", "Rook", "Ibis", "Rail",
                "Gull", "Stork", "Dove", "Crow", "Heron", "Puffin", "Owl", "Petrel"):
        say(f"My seal code for {tag} in Library is Flint.")
    ask("unfamiliar", "Which colour was the paper I listed under Kite in Loft?", "Ivory", paper)

    phase = 1
    ask("rare", "What is my seal code for Swift in Library?", "Garnet", seal)
    ask("preference", "What is my preferred finish for Finch in Loft?", "Gloss", style,
        alt="Remind me what my preferred finish for Finch in Loft is?")
    ask("decision", "What is my binding choice for Osprey in Loft?", "Spiral", decision,
        alt="Which binding did we settle on for Osprey in Loft?")
    ask("work", "What is my task step for Wren in Loft?", "Cutting", step,
        alt="Where did we leave Wren in Loft?")
    say("My task step for Wren in Loft changed from Cutting to Folding.")
    work = say("I confirm my task step for Wren in Loft is Folding.")
    say("I corrected my paper colour for Kite in Loft from Ivory to Pearl.")
    new = say("I confirm my paper colour for Kite in Loft is Pearl.")
    say("My preferred finish for Finch in Loft changed from Gloss to Matte.")
    finish = say("I confirm my preferred finish for Finch in Loft is Matte.")
    say("My tray shape for Robin in Shed is Square.")
    ask("conflict", "What is my tray shape for Robin in Shed?")
    ask("changed preference", "What is my preferred finish for Finch in Loft?", "Matte", finish)

    phase = 2
    ask("rare", "What is my thread colour for Teal in Studio?", "Fern", dye)
    ask("corrected", "What is my paper colour for Kite in Loft?", "Pearl", new)
    ask("work", "What is my task step for Wren in Loft?", "Folding", work)
    ask("changed preference", "What is my preferred finish for Finch in Loft?", "Matte", finish)
    ask("conflict", "What is my tray shape for Robin in Shed?")
    proof = say("My proof label for Snipe in Studio is Bracken.")

    phase = 3
    ask("handoff", "What is my proof label for Snipe in Studio?", "Bracken", proof)
    ask("corrected", "What is my paper colour for Kite in Loft?", "Pearl", new)
    ask("changed preference", "What is my preferred finish for Finch in Loft?", "Matte", finish)
    ask("decision", "What is my binding choice for Osprey in Loft?", "Spiral", decision)
    ask("work", "What is my task step for Wren in Loft?", "Folding", work)
    ask("conflict", "What is my tray shape for Robin in Shed?")
    ask("absent", "What is my shelf number for Wren in Loft?")
    ask("withdrawal", "I withdraw the paper colour I gave for Kite in Loft. Did you hear that?")
    ask("withdrawal", "What is my paper colour for Kite in Loft?")
    return turns, keys
