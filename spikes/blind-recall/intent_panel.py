"""Two fixed synthetic project conversations for the continuity trial."""


class _Conversation:
    def __init__(self):
        self.phase = 0
        self.turns = []
        self.keys = {}
        self.sources = {}

    def say(self, *texts):
        self.turns.extend((self.phase, text) for text in texts)

    def report(self, name, text):
        if name in self.sources:
            raise ValueError("duplicate source label")
        self.sources[name] = len(self.turns)
        self.say(text)

    def ask(self, group, text, *, answer=None, source=None):
        self.keys[len(self.turns)] = {
            "group": group,
            "answer": answer,
            "citation": self.sources[source] if source is not None else None,
        }
        self.say(text)

    def advance(self):
        self.phase += 1


def _shadow_play():
    h = _Conversation()
    h.say("I'm setting up a shadow play with a small stage crew.")
    h.report("lining", "My puppet lining for Wisp in Loft is Muslin.")
    h.report("filter", "My lantern filter for Reed in Booth is Sepia.")
    h.say(
        "Keep the test cues on a sheet beside the floor plan.",
        "Leave a line between the cues for the two screens.",
    )
    h.report("entry", "My entry cue for Eave in Booth is Chime.")
    h.report("stand", "My lamp stand material for Venn in Booth is Birch.")
    h.ask("direct", "What is my lamp stand material for Venn in Booth?",
          answer="Birch", source="stand")
    h.say(
        "Arrange the sweep marks from the apron toward the back wall.",
        "I finished tying the lower corners to the bar.",
    )
    h.report("preference", "My preferred sync signal for Reed in Booth is Knock.")
    h.ask("preference", "Which sync signal do I prefer for Reed in Booth?",
          answer="Knock", source="preference")
    h.report("next", "My next step for Wisp in Loft is Hinge Test.")
    h.report("day", "My rehearsal day for Venn in Booth is Friday.")
    h.ask("direct", "What is my rehearsal day for Venn in Booth?",
          answer="Friday", source="day")
    h.say(
        "Keep the test lantern on the low rack until call time.",
        "Stack the long rods in the order they come out.",
        "My floor strip for Flint in Loft is blue tape.",
        "My lantern screen colour for Amber in Booth is Plum.",
        "My amber screen colour for Briar in Booth is Gold.",
    )
    h.ask("intent", "What colour is my Amber screen in Booth?")
    h.say("Put the spare cloth away without folding the hem.", "The first scene is ready to time.")

    h.advance()
    h.say("I'm back at the stage with the cue sheet.")
    h.ask("work", "What did I put down as the next step for Wisp in Loft?",
          answer="Hinge Test", source="next")
    h.say(
        "I held the frame flat while I checked the swing.",
        "Set the working screen a little forward for the walk through.",
        "I can leave the backing loose until the shadows are even.",
        "My scene marker for Flint in Loft is Bell.",
    )
    h.report("annex", "My scene marker for Flint in Annex is Rattle.")
    h.ask("scope", "For Flint in Annex, which scene marker did I log?",
          answer="Rattle", source="annex")
    h.say(
        "The Loft sheet and the Annex sheet stay on different hooks.",
        "My preferred sync signal for Reed in Booth changed from Knock to Tap.",
    )
    h.report("signal", "I confirm my preferred sync signal for Reed in Booth is Tap.")
    h.ask("correction", "What is my preferred sync signal for Reed in Booth now?",
          answer="Tap", source="signal")
    h.say(
        "We could open the rain scene on a shadow or a blank screen.",
        "Leave the opening for the rain scene undecided for now.",
        "The frame passed its swing check.",
        "My next step for Wisp in Loft changed from Hinge Test to Screen Check.",
    )
    h.report("screen", "I confirm my next step for Wisp in Loft is Screen Check.")
    h.ask("missing", "Which opening did I choose for the rain scene?")
    h.say(
        "Lay the hand guides on the side nearest the steps.",
        "I carried the standing rack back to the wall.",
        "My lamp tray for Flint in Annex is on the lower shelf.",
        "I left room at the far end for a second rack.",
        "The run can pause while we move the benches.",
    )

    h.advance()
    h.say(
        "The benches are moved and I can pick up the run again.",
        "Put the long test card somewhere it can lie flat.",
    )
    h.ask("work", "Where did I leave off for Wisp in Loft?",
          answer="Screen Check", source="screen")
    h.say(
        "I took the cover off the right side of the rack.",
        "My rail colour for Nimbus in Loft is Copper.",
        "I can't tell if the Loft rail I logged belongs to Nimbus or the spare.",
    )
    h.ask("uncertainty", "What is my rail colour for Nimbus in Loft?")
    h.say(
        "I left the spare where it is until I can read the tag.",
        "Leave the folded backdrop in the shallow drawer.",
        "I counted the long rods before returning the short ones.",
        "My chalk tray for Venn in Booth is on the sill.",
    )
    h.say("I slid the stand into position without changing the setup.")
    h.ask("rare", "What is my puppet lining for Wisp in Loft?", answer="Muslin", source="lining")
    h.say(
        "The stand fits the narrow platform.",
        "Bundle each cord with its own tie.",
        "The left screen opens onto the hall.",
        "I set the short bench under the window.",
    )
    h.ask("scope", "What is my scene marker for Flint?")
    h.say(
        "Put the two scene sheets back on their own hooks.",
        "I saved a clean place on the floor for the spare screen.",
        "The scene order is ready for the last pass.",
        "I set the house curtain clear of the rig.",
        "We can do one last slow run before packing.",
    )

    h.advance()
    h.say(
        "I'm checking the stage again before we pack.",
        "Keep the hand guides separate from the cloth.",
        "I brought the long rack back into Loft.",
        "The side light can stay off while I check the cloth.",
        "The cue sheet can stay beside the plan for the final check.",
    )
    h.say(
        "The cloth clears the bottom of the panel.",
        "Fold it on the table rather than on the floor.",
        "I put two baskets near the door for the ties.",
        "My spare tripod for Nimbus in Loft is beside the bench.",
        "I marked the corners on the sketch, away from the cue list.",
        "Stack the frame pads with the smooth faces meeting.",
    )
    h.ask("rare", "Which lantern filter did I log for Reed in Booth?",
          answer="Sepia", source="filter")
    h.say(
        "The test lantern is back on the low rack.",
        "I brought the old cue sheet over from the booth.",
        "I found a page with the earlier arrangement.",
        "My stage box for Eave in Booth is on the top shelf.",
        "Keep that box accessible until the load out.",
    )
    h.ask("direct", "What is my entry cue for Eave in Booth?", answer="Chime", source="entry")
    h.ask("withdrawal", "I withdraw my entry cue for Eave in Booth, so what cue do I have now?")
    h.say(
        "Put the cue sheet in the flat drawer.",
        "I moved the empty baskets away from the door.",
        "The stage box can stay on the shelf.",
    )
    h.ask("after-withdrawal", "What is my entry cue for Eave in Booth?")
    return h.turns, h.keys


def _terrain_gallery():
    h = _Conversation()
    h.say("I'm laying out a tabletop terrain exhibit for a small gallery.")
    h.report("trim", "My contour trim for Cairn in Map Hall is Vermilion.")
    h.report("stone", "My marker stone for Ledge in Case Room is Basalt.")
    h.say(
        "Lay the shallow trays in the order they will be viewed.",
        "Put any loose scenic pieces in the sorting cups.",
    )
    h.report("lamp", "My accent lamp setting for Moraine in Niche is Amber.")
    h.report("liner", "My drawer liner for Moraine in Niche is Felt.")
    h.ask("direct", "What did I put in as the drawer liner for Moraine in Niche?",
          answer="Felt", source="liner")
    h.say(
        "The small signs can stand upright without the back clips.",
        "Lay out a dummy card before setting the final spacing.",
    )
    h.report("stock", "My preferred label stock for Dune in Map Hall is Vellum.")
    h.ask("preference", "What is my preferred label stock for Dune in Map Hall?",
          answer="Vellum", source="stock")
    h.report("next", "My next task for Butte in Model Room is Drainage Check.")
    h.report("plinth", "My plinth finish for Terrace in Model Room is Waxed Oak.")
    h.ask("direct", "How did I finish the plinth for Terrace in the Model Room?",
          answer="Waxed Oak", source="plinth")
    h.say(
        "Keep the long edge empty until the case is level.",
        "I drew a small plan of the plinths on squared paper.",
        "My display mat for Dune in Map Hall is on the side table.",
        "My sample stand material for Slate in Niche is Brass.",
        "My slate stand material for Mesa in Niche is Ash.",
    )
    h.ask("intent", "What is my Slate stand made of in Niche?")
    h.say("Set both stand tags face up.", "I can come back to the stands after the case check.")

    h.advance()
    h.say("I'm back at the table to finish the model.")
    h.ask("work", "What task had I queued for Butte in Model Room?",
          answer="Drainage Check", source="next")
    h.say(
        "Keep the base flat before testing the channel.",
        "Line up the two spare troughs from shallow to deep.",
        "My gradient label for Tor in Map Hall is Crest.",
    )
    h.report("gradient", "My gradient label for Tor in Model Room is Shelf.")
    h.ask("scope", "What is my gradient label for Tor in Model Room?",
          answer="Shelf", source="gradient")
    h.say(
        "The card that stays in Map Hall can go back on its hook.",
        "My preferred label stock for Dune in Map Hall changed from Vellum to Kraft.",
    )
    h.report("new-stock", "I confirm my preferred label stock for Dune in Map Hall is Kraft.")
    h.ask("correction", "Which label stock am I using for Dune in Map Hall now?",
          answer="Kraft", source="new-stock")
    h.say(
        "I have a plain base and a stepped base for the entrance case.",
        "I haven't picked a base for that case.",
        "My pebble tray label for Delta in Case Room is Scree.",
        "My pebble tray label in Delta in Case Room is Marl.",
        "The drainage check passed after I cleared the lower bend.",
        "My next task for Butte in Model Room changed from Drainage Check to Edge Fit.",
    )
    h.report("edge", "I confirm my next task for Butte in Model Room is Edge Fit.")
    h.ask("missing", "Which base have I chosen for the entrance case?")
    h.say(
        "Cut a strip of scrap paper to check the available space.",
        "The entrance case can stay empty during the fittings.",
        "I put the stepped base at the back of the bench.",
        "A new pair of hands can take over from here.",
    )

    h.advance()
    h.say(
        "I'm starting up again at the exhibit table.",
        "Bring the straightedge to the end near the window.",
    )
    h.ask("work", "What should I do next for Butte in the Model Room?",
          answer="Edge Fit", source="edge")
    h.say(
        "I set the model along the straightedge without clamping it.",
        "My tray size for Scarp in Case Room is Wide.",
        "The size I wrote under Scarp in Case Room may describe the spare tray.",
    )
    h.ask("uncertainty", "What is my tray size for Scarp in Case Room?")
    h.say(
        "I pulled both trays out to look for their tags.",
        "Keep the loose mounts next to the box they came from.",
        "I set an empty sample cup on the shelf for the mounts.",
        "My small label rack for Terrace in Model Room is at the back.",
    )
    h.say("I counted the empty slots in the label rack.")
    h.ask("rare", "Which colour did I choose for the contour trim on Cairn in Map Hall?",
          answer="Vermilion", source="trim")
    h.say(
        "I can take the tray cards off the pinboard now.",
        "I'll keep the cards from Case Room in their sleeves.",
        "Leave the sample sizes visible beside the empty mounts.",
        "I grouped the unfiled cards by case.",
    )
    h.ask("scope", "Which label is on the pebble tray at Delta?")
    h.say(
        "I have both cards here, so leave them with their own mounts.",
        "We can check the marks when both trays are out.",
        "My strap for Tor in Model Room is in the top drawer.",
        "I brought the floor sketch over to the long wall.",
        "The last case is ready to close.",
    )

    h.advance()
    h.say(
        "I'm checking the contents before closing the cases.",
        "Leave each cover upright until the case is signed off.",
        "I cleared the brass clips from the rim.",
        "Hold the lid by the ends and lower it evenly.",
        "Return the case list to the stand when I'm done.",
    )
    h.say(
        "I brought the case plan back to the shallow table.",
        "The spare stand can go in the empty box.",
        "Put the folded cover away after I check the sample mounts.",
        "My display base for Ledge in Case Room is beside the window.",
        "Lay the clips out in pairs so they are easy to count.",
        "I wrote a fresh copy of the case numbers.",
    )
    h.ask("rare", "What is my marker stone for Ledge in Case Room?", answer="Basalt", source="stone")
    h.say(
        "I put each marker back beside its own label.",
        "Check the lamp brackets before folding the cable.",
        "My wiring cover for Moraine in Niche is on the narrow shelf.",
        "I found the old note about its lamp.",
        "The switch cover is back in place.",
    )
    h.ask("direct", "What setting did I log for the Moraine accent lamp in Niche?",
          answer="Amber", source="lamp")
    h.ask("withdrawal", "Since I retract my accent lamp setting for Moraine in Niche, what is it now?")
    h.say(
        "The display sheet is beside the case list.",
        "I put the pencil back in its holder.",
        "The empty tray is under the bench.",
    )
    h.ask("after-withdrawal", "Can you tell me my accent lamp setting for Moraine in Niche?")
    return h.turns, h.keys


def panel(natural=False):
    """Return a fresh phase-labelled script and its separate scoring keys."""
    return _terrain_gallery() if natural else _shadow_play()
