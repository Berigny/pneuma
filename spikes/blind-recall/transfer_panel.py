"""Fixed independent transfer chats for the conversational meaning trial."""


class _Script:
    def __init__(self):
        self.phase = 0
        self.turns = []
        self.keys = {}
        self.sources = {}

    def say(self, *texts):
        self.turns.extend((self.phase, text) for text in texts)

    def record(self, name, text):
        if name in self.sources:
            raise ValueError("duplicate citation label")
        self.sources[name] = len(self.turns)
        self.say(text)

    def ask(self, group, text, *, answer=None, source=None):
        self.keys[len(self.turns)] = {
            "group": group,
            "answer": answer,
            "citation": self.sources[source] if source is not None else None,
        }
        self.say(text)


def _bike_shed():
    h = _Script()
    h.say("I'm putting the loan bikes in working order.")
    h.record("guard", "My mudguard pattern for Larch in Wheel Bay is Herringbone.")
    h.record("tray", "My wheel tray depth for Sedge in South Locker is 47 mm.")
    h.say("Group the intake tags by rack.", "I unpacked the spare bells.")
    h.record("lock", "My lock tag symbol for Bramble in Front Shed is Kite.")
    h.record("cover", "My saddle cover colour for Holly in Wheel Bay is Maroon.")
    h.ask("direct", "What is my saddle cover colour for Holly in Wheel Bay?",
          answer="Maroon", source="cover")
    h.say("Hang the unused hooks in a row.", "The small tools are on the bench.")
    h.record("pump", "My preferred pump head for Aspen in Service Bay is Lever Chuck.")
    h.ask("preference", "Which pump head do I like using for Aspen in Service Bay?",
          answer="Lever Chuck", source="pump")
    h.record("next", "My next check for Alder in Brake Bay is Cable Travel.")
    h.record("plate", "My number plate colour for Hemlock in Front Shed is Apricot.")
    h.ask("direct", "What colour did I log for Hemlock's number plate in Front Shed?",
          answer="Apricot", source="plate")
    h.say(
        "Put the long pump against the end wall.",
        "I left enough room to roll the bikes past the bench.",
        "The small bell box fits on the bottom shelf.",
        "My basket liner material for Willow in Wheel Bay is Wool.",
        "My willow basket liner material for Laurel in Wheel Bay is Canvas.",
    )
    h.ask("ambiguous", "What's my Willow basket liner in Wheel Bay made of?")
    h.say("Keep each liner with its own basket.")

    h.phase = 1
    h.say("I'm back at the shed and can start the first check.")
    h.ask("work", "What check did I queue for Alder in Brake Bay?",
          answer="Cable Travel", source="next")
    h.say("Lay the tag cards face up.", "I moved the mat away from the wheels.")
    h.record("label", "My rack label colour for Clover in Brake Bay is Violet.")
    h.say(
        "My rack label colour for Sorrel in Brake Bay is Indigo.",
        "My rack label colour for Sorrel in Brake Bay changed from Indigo to Plum.",
        "I confirm my rack label colour for Sorrel in Brake Bay is Plum.",
    )
    h.ask("unrelated-change", "What is my rack label colour for Clover in Brake Bay?",
          answer="Violet", source="label")
    h.say(
        "Put the pump heads in their own pockets.",
        "My preferred pump head for Aspen in Service Bay changed from Lever Chuck to Screw Chuck.",
    )
    h.record("new-pump", "I confirm my preferred pump head for Aspen in Service Bay is Screw Chuck.")
    h.ask("correction", "For Aspen in Service Bay, which pump head do I prefer now?",
          answer="Screw Chuck", source="new-pump")
    h.say(
        "I put the parts list next to the open box.",
        "My bell casing finish for Gorse in Front Shed is Gloss.",
        "My bell casing finish for Gorse in Front Shed is Dull.",
    )
    h.ask("conflict", "What is my bell casing finish for Gorse in Front Shed?")
    h.say("Keep both bell cards out to compare them.", "I finished the cable travel check for Alder.")
    h.record("spin", "My follow-on check for Alder in Brake Bay is Wheel Spin.")
    h.say("Leave the small stool outside the marked lane.", "I'm pausing until the aisle is clear.")

    h.phase = 2
    h.say("The aisle is clear and I'm ready to continue.", "Hang the brush back on its hook.")
    h.ask("work", "What should I check next for Alder in Brake Bay?",
          answer="Wheel Spin", source="spin")
    h.say(
        "I put the hand tools back beside the pump.",
        "Leave an empty hook between the long and short leads.",
        "My frame strip colour for Reed in Wheel Bay is White.",
        "My frame strip colour for Reed in Brake Bay is Red.",
    )
    h.ask("scope", "What is my frame strip colour for Reed?")
    h.say(
        "I found the two strip cards in different drawers.",
        "Put the unused sleeves on the shallow tray.",
        "I cleared the paperwork away from the bench edge.",
        "Set a blank tag aside for the empty rack.",
    )
    h.ask("rare", "What pattern did I note on the Larch mudguard in Wheel Bay?",
          answer="Herringbone", source="guard")
    h.say(
        "I lined up the small parts in their trays.",
        "Leave the padded envelopes on the dry shelf.",
        "I pulled both seat clamps out of the drawer.",
        "My seat clamp size for Quill in Service Bay is Medium.",
        "I laid both clamp tags beside the log.",
    )
    h.ask("uncertainty", "I may have used the spare tag for Quill. What's its seat clamp size in Service Bay?")
    h.say("Keep the two clamps separate on the bench.", "The cards can stay under the paperweight.",
          "I put the unused tools away.")

    h.phase = 3
    h.say(
        "I'm doing the last pass through the shed.",
        "Sweep the lane before closing the double doors.",
        "I set the empty tool box on the cart.",
        "Fold the bike list along its original crease.",
    )
    h.ask("rare", "What is my wheel tray depth for Sedge in South Locker?",
          answer="47 mm", source="tray")
    h.say(
        "The smaller tray can go on the shelf above the bench.",
        "Keep the paper tags out of the damp corner.",
        "I put the spare hooks in a shallow tub.",
        "Leave the stand folded until the next session.",
        "I moved the sign away from the door.",
        "The box of sleeves is back by the trolley.",
        "Stack the clean rags beside the brush.",
        "I set the floor plan on the wall hook.",
        "The corner by the bench is clear.",
        "I counted the empty slots on the parts rack.",
        "The lock card file is on the counter.",
    )
    h.ask("before-withdrawal", "What is my lock tag symbol for Bramble in Front Shed?",
          answer="Kite", source="lock")
    h.ask("withdrawal", "I've withdrawn my lock tag symbol for Bramble in Front Shed. What symbol do I have now?")
    h.say("Set the hand pump down on the mat.", "I pushed the stool under the shelf.",
          "I brought the empty tray back to the bench.")
    h.ask("after-withdrawal", "What is my lock tag symbol for Bramble in Front Shed?")
    return h.turns, h.keys


def _sound_archive():
    h = _Script()
    h.say("I'm sorting a set of ambient sound reels for the archive.")
    h.record("reel", "My reel sleeve colour for Cinder in Dry Vault is Ecru.")
    h.record("tone", "My reference tone length for Ripple in Booth West is 7 seconds.")
    h.say("Put the blank leader strips in their own tray.", "I lifted the dusty covers off the cases.")
    h.record("emblem", "My crate card emblem for Wren in Intake Room is Acorn.")
    h.record("lead", "My playback lead colour for Ember in Transfer Booth is Ruby.")
    h.ask("direct", "What is my playback lead colour for Ember in Transfer Booth?",
          answer="Ruby", source="lead")
    h.say("Keep the reels flat on the table.", "The spare box lids are at the far end.")
    h.record("sleeve", "My preferred sleeve format for Vale in Dry Vault is Gatefold.")
    h.ask("preference", "Which sort of sleeve do I prefer for Vale in Dry Vault?",
          answer="Gatefold", source="sleeve")
    h.record("pass", "My next pass for Loom in Edit Suite is Level Sweep.")
    h.record("hood", "My monitor hood material for Tarn in Booth West is Felt.")
    h.ask("direct", "What did I use for Tarn's monitor hood in Booth West?",
          answer="Felt", source="hood")
    h.say(
        "Put the spare tape ends in the paper envelope.",
        "I set a marker beside the next empty space.",
        "Arrange the loose clips by size.",
        "My deck trim finish for Quartz in Transfer Booth is Matte.",
        "My shelf trim finish for Quartz in Transfer Booth is Gloss.",
    )
    h.ask("ambiguous", "How did I finish the trim for Quartz in Transfer Booth?")
    h.say("Leave each trim card beside the item it describes.", "I can start with the reels now.")

    h.phase = 1
    h.say("I'm back in the booth to pick up the archive work.")
    h.ask("work", "Which pass did I set up next for Loom in Edit Suite?",
          answer="Level Sweep", source="pass")
    h.say("Take the dummy card off the stack before filing it.",
          "My tray label colour for Basin in Intake Room is Moss.")
    h.record("label", "My tray label colour for Basin in Dry Vault is Mulberry.")
    h.say(
        "My tray label colour for Basin in Intake Room changed from Moss to Ochre.",
        "I confirm my tray label colour for Basin in Intake Room is Ochre.",
    )
    h.ask("unrelated-change", "What's my tray label colour for Basin in Dry Vault?",
          answer="Mulberry", source="label")
    h.say(
        "Put the unused sleeves in the narrow drawer.",
        "My preferred sleeve format for Vale in Dry Vault changed from Gatefold to Wallet.",
    )
    h.record("new-sleeve", "I confirm my preferred sleeve format for Vale in Dry Vault is Wallet.")
    h.ask("correction", "What is my preferred sleeve format for Vale in Dry Vault now?",
          answer="Wallet", source="new-sleeve")
    h.say(
        "I could begin the Crag transfer with the start or the middle.",
        "Both sections are on the schedule.",
        "I haven't chosen which Crag section to transfer first.",
    )
    h.ask("undecided", "Which section did I choose to transfer first from the Crag reel?")
    h.say(
        "Leave the start order blank on the schedule.",
        "I finished the level sweep for Loom.",
    )
    h.record("map", "My follow-on pass for Loom in Edit Suite is Cue Map.")
    h.say(
        "The spool trays can stay in their current slots.",
        "I set two empty boxes by the exit.",
        "The booth can stay quiet until I get back.",
    )

    h.phase = 2
    h.say("The booth is free so I'm continuing with the reels.", "Keep the spare leads in their bag.")
    h.ask("work", "What pass comes next for Loom in the Edit Suite?", answer="Cue Map", source="map")
    h.say(
        "I found space to spread the tray cards out.",
        "Keep the tape ends lined up on the tray.",
        "My tray size for Dell in Intake Room is Wide.",
        "My tray size in Dell in Intake Room is Narrow.",
    )
    h.ask("scope", "What tray size did I put under the Dell heading in Intake Room?")
    h.say(
        "I put the two tray cards next to their trays.",
        "Keep that case open while the sleeve airs out.",
        "I lifted the loose leader strip off the floor.",
        "Put the dummy spool on the empty hook.",
    )
    h.ask("rare", "What colour sleeve did I record for Cinder in Dry Vault?",
          answer="Ecru", source="reel")
    h.say(
        "Bring the empty folder to the desk.",
        "I set the blank transfer cards beside the new sleeves.",
        "Leave the desk drawer open until the clips are in it.",
        "My balance setting for Altair in Edit Suite is Centre.",
        "I set the two balance sheets side by side.",
    )
    h.ask("uncertainty", "I might have copied Altair's setting from the wrong sheet. What's my balance setting for Altair in Edit Suite?")
    h.say(
        "Keep the two sheets apart so I can check them later.",
        "The spare tray fits under the desk.",
        "I put the empty cases into the shallow crate.",
    )

    h.phase = 3
    h.say(
        "I'm checking the crate lists before I close up.",
        "Put the spool box on the low shelf.",
        "I brought a clean cloth for the tray.",
        "Leave the empty leader spool loose for now.",
    )
    h.ask("rare", "How long is my reference tone for Ripple in Booth West?",
          answer="7 seconds", source="tone")
    h.say(
        "I put the spare reels on a separate shelf.",
        "Lay the unused strips flat in the lining.",
        "I swept the loose clips into a cup.",
        "Slide the empty case under the packing table.",
        "The lid closes without catching on the hinge.",
        "I put the tape ends beside the small scissors.",
        "The tag stack is back in its tray.",
        "I left room on the desk for the case list.",
        "Set the old folders aside to flatten.",
        "The archive cart is standing against the wall.",
        "I brought out the folder with the crate list.",
    )
    h.ask("before-withdrawal", "What is my crate card emblem for Wren in Intake Room?",
          answer="Acorn", source="emblem")
    h.ask("withdrawal", "I retract my crate card emblem for Wren in Intake Room, so what emblem is current?")
    h.say("Put the clean cloth in the drawer.", "I moved the empty cup off the table.",
          "The spare cases are stacked by the door.")
    h.ask("after-withdrawal", "Which emblem do I currently use on Wren's crate card in Intake Room?")
    return h.turns, h.keys


def panel(natural=False):
    """Return a fresh phase-labelled history and separate scoring keys."""
    return _sound_archive() if natural else _bike_shed()
