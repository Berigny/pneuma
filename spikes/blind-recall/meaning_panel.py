"""Two independently authored synthetic project chats for E77."""


class _Script:
    def __init__(self):
        self.phase = 0
        self.turns = []
        self.keys = {}
        self.sources = {}

    def say(self, *prompts):
        self.turns.extend((self.phase, prompt) for prompt in prompts)

    def record(self, name, text):
        if name in self.sources:
            raise ValueError("duplicate source")
        self.sources[name] = len(self.turns)
        self.say(text)

    def ask(self, group, text, *, answer=None, source=None):
        self.keys[len(self.turns)] = {
            "group": group,
            "answer": answer,
            "citation": self.sources[source] if source is not None else None,
        }
        self.say(text)


def _rain_survey():
    h = _Script()
    h.say("I'm sorting gear for the rain survey.")
    h.record("vane", "My reference vane finish for Dovetail in East Terrace is Frosted Brass.")
    h.record("tube", "My gauge tube width for Hazel in Gate Court is 31 mm.")
    h.say("Group the check sheets by site.", "I have laid out the spare tags.")
    h.record("marker", "My alignment marker for Tansy in Rain Shed is Cobalt.")
    h.record("rack", "My sample rack colour for Maple in Gauge House is Burgundy.")
    h.ask("direct", "What is my sample rack colour for Maple in Gauge House?",
          answer="Burgundy", source="rack")
    h.say("Set the wet sheets on the flat tray.", "I took the covers off the racks.")
    h.record("preference", "My preferred marker for Oxeye in Gauge House is Chalk.")
    h.ask("direct", "Which marker do I like to use for Oxeye in Gauge House?",
          answer="Chalk", source="preference")
    h.record("next", "My next check for Yew in Rain Shed is Level Test.")
    h.record("sleeve", "My staff sleeve material for Stonecrop in West Walk is Canvas.")
    h.ask("direct", "What material did I log for Stonecrop's staff sleeve in West Walk?",
          answer="Canvas", source="sleeve")
    h.say(
        "Stack the route sheets in the order I will walk them.",
        "Leave the measuring sticks on the bench for now.",
        "I moved the wire basket away from the door.",
        "My gauge cover material for Alder in Gate Court is Copper.",
        "My alder cover material for Plover in Gate Court is Tin.",
    )
    h.ask("ambiguous", "What material did I pick for my Alder cover in Gate Court?")
    h.say("Put each cover beside its own tag.")

    h.phase = 1
    h.say("I'm picking up the survey at the shed.")
    h.ask("work", "What did I line up next for Yew in Rain Shed?",
          answer="Level Test", source="next")
    h.say("I wiped the bench before setting down the gauges.", "The small tray can go on the left.")
    h.record("ink", "My collector label ink for Bracken in East Terrace is Sienna.")
    h.say(
        "My collector tray depth for Bracken in East Terrace is 12 cm.",
        "My collector tray depth for Bracken in East Terrace changed from 12 cm to 14 cm.",
        "I confirm my collector tray depth for Bracken in East Terrace is 14 cm.",
    )
    h.ask("unrelated-change", "What is my collector label ink for Bracken in East Terrace?",
          answer="Sienna", source="ink")
    h.say(
        "Keep the sample bottles upright on the board.",
        "My preferred marker for Oxeye in Gauge House changed from Chalk to Graphite.",
    )
    h.record("new-marker", "I confirm my preferred marker for Oxeye in Gauge House is Graphite.")
    h.ask("correction", "What is my preferred marker for Oxeye in Gauge House now?",
          answer="Graphite", source="new-marker")
    h.say(
        "I could check overflow on either side of the path.",
        "Both banks are clear enough to approach.",
        "I haven't chosen a side for the overflow check.",
    )
    h.ask("undecided", "Which side of the path did I choose for the overflow check?")
    h.say("Put a blank line on the route sheet for that decision.", "I finished the level test at Yew.")
    h.record("follow-on", "My follow-on check for Yew in Rain Shed is Drain Run.")
    h.say("The gear can wait in the shed during the break.", "Leave the door clear for the trolley.")

    h.phase = 2
    h.say("I'm back from the break.", "Sort the clean buckets away from the used ones.")
    h.ask("work", "What's my next move at Yew in Rain Shed after the level is checked?",
          answer="Drain Run", source="follow-on")
    h.say(
        "I brought a towel for the measuring bench.",
        "Set the empty sample jars near the edge of the shelf.",
        "The outer hook can take the last bag.",
        "My gauge flag colour for Briar in Gate Court is Green.",
        "My gauge flag colour in Briar in Gate Court is Yellow.",
    )
    h.ask("scope", "What colour is my gauge flag at Briar in Gate Court?")
    h.say(
        "Leave the station tags where they are.",
        "I copied the route onto a clean card.",
        "Keep all the wet cards apart while they dry.",
    )
    h.ask("rare", "What is my reference vane finish for Dovetail in East Terrace?",
          answer="Frosted Brass", source="vane")
    h.say(
        "I found room for the small rack beside the window.",
        "Put the blunt pencil in the tray with the cards.",
        "I carried the two brackets down from the rack.",
        "My bracket size for Vetch in Rain Shed is Narrow.",
        "I set both bracket tags beside the log.",
    )
    h.ask("uncertainty", "I may have copied the spare tag for Vetch, so what's my bracket size in Rain Shed?")
    h.say(
        "Keep the two brackets on separate hooks.",
        "I put an empty folder out for the check sheets.",
        "The survey sheets are stacked by the door.",
    )

    h.phase = 3
    h.say(
        "I'm doing a final pass before packing the gear.",
        "Fold the route map along the old creases.",
        "I brought the empty tote to the bench.",
        "Leave the spare tubes where they can air out.",
    )
    h.ask("rare", "How wide did I record the gauge tube for Hazel in Gate Court?",
          answer="31 mm", source="tube")
    h.say(
        "Wipe the ruler and put it back in the case.",
        "I set the pencil stubs aside for the next round.",
        "My box tray for Maple in Gauge House is on the middle shelf.",
        "Include the gate map with the stack of site sheets.",
        "I closed the latch on the equipment cart.",
        "I made a tally of the empty sample jars.",
        "Put the rain covers away flat.",
        "I put the spare rope in the tote.",
        "Leave the route board on its usual hook.",
        "The blue folder is dry enough to close.",
        "I put the route sheet beside the small notebook.",
    )
    h.ask("before-withdrawal", "What is my alignment marker for Tansy in Rain Shed?",
          answer="Cobalt", source="marker")
    h.ask("withdrawal", "Now that I withdraw my alignment marker for Tansy in Rain Shed, what is it?")
    h.say("Put the notebook in the tote.", "The rack is dry.", "I moved the cart to the doorway.")
    h.ask("after-withdrawal", "What is my alignment marker for Tansy in Rain Shed?")
    return h.turns, h.keys


def _tile_mockup():
    h = _Script()
    h.say("I'm putting together a sample tile wall for the hall.")
    h.record("spacer", "My tile spacer shape for Finch in Courtyard is Rhombus.")
    h.record("stamp", "My relief stamp material for Mallow in Dry Room is Cherrywood.")
    h.say(
        "Lay the loose tiles on clean cloths.",
        "The small samples can go at the end of the table.",
    )
    h.record("symbol", "My rack card symbol for Rowan in Pattern Room is Compass.")
    h.record("slip", "My slip bowl colour for Kestrel in Sample Room is Marigold.")
    h.ask("direct", "What is my slip bowl colour for Kestrel in Sample Room?",
          answer="Marigold", source="slip")
    h.say("Arrange the sample cards from pale to dark.", "I swept the bench clear.")
    h.record("layout", "My preferred layout for Birch in Pattern Room is Staggered.")
    h.ask("direct", "How did I want to lay out the Birch tiles in Pattern Room?",
          answer="Staggered", source="layout")
    h.record("trial", "My next trial for Rush in Kiln Annex is Corner Fit.")
    h.record("board", "My drying board shelf for Heron in Dry Room is Lower Bay.")
    h.ask("direct", "Which shelf did I assign to Heron's drying board in Dry Room?",
          answer="Lower Bay", source="board")
    h.say(
        "Set one blank card aside for the last tile.",
        "I turned the long boards so their labels face out.",
        "Leave a space for the next sample board.",
        "My border tile finish for Quartz in Pattern Room is Matte.",
        "My sample board finish for Quartz in Pattern Room is Satin.",
    )
    h.ask("ambiguous", "Can you give me my finish for Quartz in Pattern Room?")
    h.say("Keep both finish cards on their own samples.", "The table is ready for the test.")

    h.phase = 1
    h.say("I'm back in the hall with the sample cards.")
    h.ask("work", "Which trial did I queue up for Rush in Kiln Annex?",
          answer="Corner Fit", source="trial")
    h.say(
        "Put the corner samples in a row so I can compare them.",
        "My rim glaze for Fern in Sample Room is Olive.",
    )
    h.record("glaze", "My rim glaze for Fern in Dry Room is Honey.")
    h.say(
        "My rim glaze for Fern in Sample Room changed from Olive to Fawn.",
        "I confirm my rim glaze for Fern in Sample Room is Fawn.",
    )
    h.ask("unrelated-change", "What is my rim glaze for Fern in Dry Room?",
          answer="Honey", source="glaze")
    h.say(
        "Move the spare rulers away from the samples.",
        "My preferred layout for Birch in Pattern Room changed from Staggered to Chevron.",
    )
    h.record("new-layout", "I confirm my preferred layout for Birch in Pattern Room is Chevron.")
    h.ask("correction", "What's the layout I settled on for Birch in Pattern Room?",
          answer="Chevron", source="new-layout")
    h.say(
        "The sample wall is clear of the door now.",
        "My border grout colour for Junco in Sample Room is Ivory.",
        "My border grout colour for Junco in Sample Room is Pewter.",
    )
    h.ask("conflict", "What is my border grout colour for Junco in Sample Room?")
    h.say(
        "Leave the two grout cards out where I can see them.",
        "I checked the spare board against the corner.",
        "I finished the corner fit for Rush.",
    )
    h.record("fitting", "My next fitting for Rush in Kiln Annex is Edge Dry Fit.")
    h.say(
        "Bring the clean measuring strip when I come back.",
        "The spare sample card can stay in the tray.",
        "The work can pause while the borrowed bench is away.",
    )

    h.phase = 2
    h.say("The bench is back so I'm resuming the mockup.", "Put the boards flat on the low table.")
    h.ask("work", "What fitting comes next for Rush in the Kiln Annex?",
          answer="Edge Dry Fit", source="fitting")
    h.say(
        "I set the corner samples aside after using them.",
        "Keep the board edges free of loose clips.",
        "The straight strip is on the bench.",
        "I moved the two Fern sample cards onto separate trays.",
    )
    h.ask("scope", "What is my rim glaze for Fern?")
    h.say(
        "Put a fresh towel under the last tray.",
        "The rack is clear enough to take the dry cards.",
        "I put the small spacing tools next to the board.",
        "Use a separate envelope for the damaged sample cards.",
    )
    h.ask("rare", "What shape did I record for the tile spacer marked Finch in Courtyard?",
          answer="Rhombus", source="spacer")
    h.say(
        "Set the spacers near the sketch so I can find them.",
        "I folded the sketch along the edge of the table.",
        "Keep the old tiles in their tray until the end.",
        "My tile count for Vega in Sample Room is Ten.",
        "I brought the two count cards over for the last check.",
    )
    h.ask("uncertainty", "I may have copied the other tray's count, so what is Vega's tile count in Sample Room?")
    h.say(
        "Put that pair of cards on the far side of the bench.",
        "I can count again when the two trays are in front of me.",
        "The spare tiles can stay on the table overnight.",
    )

    h.phase = 3
    h.say(
        "I'm putting away the sample tools before I leave.",
        "Slide the trays back into their own slots.",
        "I put the measuring strip on the small shelf.",
    )
    h.ask("rare", "What is my relief stamp material for Mallow in Dry Room?",
          answer="Cherrywood", source="stamp")
    h.say(
        "The shallow rack can stay open while the boards dry.",
        "I hung the shop apron by the door.",
        "Set the long straightedge on its side.",
        "I returned the spare labels to the empty box.",
        "Put the stack of sketches in the top drawer.",
        "The sample shelf is clear.",
        "I wrapped the spare display board in old cloth.",
        "The work light can stay near the bench.",
        "I set the small boxes beside the wall.",
        "Line up the empty paint cups by size.",
        "I put the plan where everyone can read it.",
        "The rack cards are back by the sample tray.",
    )
    h.ask("before-withdrawal", "Which symbol did I use on the rack card for Rowan in Pattern Room?",
          answer="Compass", source="symbol")
    h.ask("withdrawal", "I've withdrawn my rack card symbol for Rowan in Pattern Room, so what symbol is left?")
    h.say("Slide the sample tray back.", "Use the small tote for the dry cloths.", "I put the plan down.")
    h.ask("after-withdrawal", "What is my rack card symbol for Rowan in Pattern Room?")
    return h.turns, h.keys


def panel(natural=False):
    """Return a fresh set of user turns and the separate scoring keys."""
    return _tile_mockup() if natural else _rain_survey()
