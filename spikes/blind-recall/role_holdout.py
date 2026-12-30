"""Sealed synthetic evaluation cases for requests mentioning two subjects."""

from copy import deepcopy


def _case(job, question, target, domain, *lines):
    return {
        "job": job,
        "lines": list(lines),
        "question": question,
        "target": target,
        "domain": domain,
    }


_EVALUATION = {
    "r01": _case(
        "capture",
        "Record the alert tone for Vesrin in Amber Pier, please. Vesryn is taking the minutes.",
        2, "sound",
        "My alert tone for Vesryn in Amber Pier is Soft Chime.",
        "My alert tone for Vesrin in Amber Pier is Low Bell.",
        "My voice pitch for Vesrin in Amber Pier is Middle.",
    ),
    "r02": _case(
        "capture",
        "Dorel brought the reference card to the desk. Please enter the entry motion for Doral in Copper Loft.",
        1, "motion",
        "My entry motion for Doral in Copper Loft is Slow Sweep.",
        "My entry motion for Dorel in Copper Loft is Quick Lift.",
        "My entry motion for Doral in Violet Court is Small Arc.",
    ),
    "r03": _case(
        "capture",
        "For the record, what is the sample count for Tunari in Sedge Bay? Tenari is the witness from the other bench.",
        3, "measurement",
        "My sample count for Tenari in Sedge Bay is 36.",
        "My latency limit for Tunari in Sedge Bay is 180 ms.",
        "My sample count for Tunari in Sedge Bay is 52.",
    ),
    "r04": _case(
        "capture",
        "Keep Selvar on a separate card. For Selvor in Lantern Wharf, write down the icon fill from my ledger.",
        2, "visual",
        "My icon fill for Selvar in Lantern Wharf is Open Grid.",
        "My icon fill for Selvor in Lantern Wharf is Solid Amber.",
        "My label colour for Selvar in Lantern Wharf is Olive.",
    ),
    "r05": _case(
        "capture",
        "Put the label colour from this note on the new card for Kelvyn or Kelven in Moss Hall. The original note could have meant either of them.",
        None, None,
        "My label colour for Kelvyn in Moss Hall is Vermilion.",
        "My label colour for Kelven in Moss Hall is Pine Green.",
    ),
    "r06": _case(
        "capture",
        "Write down the export command for Bravin in Quartz Jetty. The card Bravan brought is a reference from the next booth.",
        None, None,
        "My export command for Bravan in Quartz Jetty is Send Copy.",
        "My export command for Bravin in Marble Dock is Bundle Notes.",
        "My approval step for Bravin in Quartz Jetty is Sign Sheet.",
    ),
    "r07": _case(
        "retrieval",
        "Marvil tagged the envelope for me. What outline colour did I record for Marvyl in Wattle Reach?",
        3, "visual",
        "My outline colour for Marvil in Wattle Reach is Coral.",
        "My border shape for Marvyl in Wattle Reach is Oval.",
        "My outline colour for Marvyl in Wattle Reach is Deep Indigo.",
        "My outline colour for Marvyl in Mint Court is Ash Grey.",
    ),
    "r08": _case(
        "retrieval",
        "Could you find the border shape for Oryden in Linen Yard? Orydan is comparing patterns on a spare sheet.",
        1, "visual",
        "My border shape for Oryden in Linen Yard is Octagon.",
        "My border shape for Orydan in Linen Yard is Rectangle.",
        "My label colour for Oryden in Linen Yard is Burgundy.",
    ),
    "r09": _case(
        "retrieval",
        "Telsin is here as a reference for the spelling. Find the label text for Telsen in Hazel Dock.",
        2, "wording",
        "My label text for Telsin in Hazel Dock is Spare Line.",
        "My label text for Telsen in Hazel Dock is Glass Ridge.",
        "My label text for Telsen in Indigo Arcade is East Ledger.",
    ),
    "r10": _case(
        "retrieval",
        "What is the voice pitch for Hurev in Slate Arch? Hurav will read the result aloud.",
        4, "sound",
        "My voice pitch for Hurav in Slate Arch is Deep.",
        "My alert tone for Hurev in Slate Arch is Triple Tap.",
        "My voice pitch for Hurev in Juniper Room is Bright.",
        "My voice pitch for Hurev in Slate Arch is Low Alto.",
    ),
    "r11": _case(
        "retrieval",
        "Vanrel and Venrel both left a card for Fern Slip. What is the slide direction on that card?",
        None, None,
        "My slide direction for Vanrel in Fern Slip is North.",
        "My slide direction for Venrel in Fern Slip is South.",
        "My entry motion for Vanrel in Fern Slip is Glide.",
    ),
    "r12": _case(
        "retrieval",
        "Peredin showed me the nearby station as a reference. What is the latency limit for Peradin in Flint Gallery?",
        None, None,
        "My latency limit for Peredin in Flint Gallery is 410 ms.",
        "My latency limit for Peradin in Opal Gallery is 320 ms.",
        "My sample count for Peradin in Flint Gallery is 24.",
    ),
    "r13": _case(
        "interpretation",
        "Nulvir is formatting the display. Which warning phrase is recorded for Nolvir in Thistle Gate?",
        2, "wording",
        "My warning phrase for Nulvir in Thistle Gate is Mind Cables.",
        "My warning phrase for Nolvir in Thistle Gate is Stay Afield.",
        "My label text for Nolvir in Thistle Gate is Lantern Path.",
    ),
    "r14": _case(
        "interpretation",
        "Read the note as a question about the label colour for Bresan in Snow Pier. Bresen is just the name on the envelope.",
        3, "visual",
        "My label colour for Bresen in Snow Pier is Dark Plum.",
        "My label text for Bresan in Snow Pier is Near Bank.",
        "My label colour for Bresan in Snow Pier is Glazed Teal.",
    ),
    "r15": _case(
        "interpretation",
        "Calven is checking how the instruction is phrased. Which approval step does the ledger assign to Calvyn in Willow House?",
        2, "action",
        "My approval step for Calven in Willow House is Check Tray.",
        "My approval step for Calvyn in Willow House is Stamp Card.",
        "My export command for Calvyn in Willow House is Send Bundle.",
    ),
    "r16": _case(
        "interpretation",
        "For Dovrek in Pearl Bend, I only need the name for comparison. Tell me the slide direction for Dovrik in Pearl Bend.",
        1, "motion",
        "My slide direction for Dovrik in Pearl Bend is Rightward.",
        "My entry motion for Dovrik in Pearl Bend is Slow Rise.",
        "My slide direction for Dovrek in Pearl Bend is Leftward.",
    ),
    "r17": _case(
        "interpretation",
        "Tivar says to read Tiver's card in Cedar Vault, while Tiver points back to Tivar's. Which label text did the note intend if the two references are both still in play?",
        None, None,
        "My label text for Tivar in Cedar Vault is Main Shelf.",
        "My label text for Tiver in Cedar Vault is Side Shelf.",
    ),
    "r18": _case(
        "interpretation",
        "What is the current outline colour for Orvane in Flint Hall? Orvene objects that the surviving colour belongs to the comparison card, and the Orvane entry was taken back.",
        None, None,
        "My outline colour for Orvene in Flint Hall is Smoke Grey.",
        "My outline colour for Orvane in Flint Hall is Russet.",
        "I withdraw my outline colour for Orvane in Flint Hall.",
    ),
    "r19": _case(
        "correction",
        "What is the corrected latency limit for Jorvik in Reed Court? Jorvek is bringing the neighbouring entry for comparison.",
        4, "measurement",
        "My latency limit for Jorvik in Reed Court is 125 ms.",
        "My latency limit for Jorvek in Reed Court is 220 ms.",
        "My sample count for Jorvik in Reed Court is 42.",
        "My latency limit for Jorvik in Reed Court changed from 125 ms to 175 ms.",
    ),
    "r20": _case(
        "correction",
        "Keep Ralven on a separate sheet. Please give the export command for Ralvyn in Obsidian Loft after the recorded change.",
        3, "action",
        "My export command for Ralvyn in Obsidian Loft is Save Page.",
        "My export command for Ralven in Obsidian Loft is Wrap Copy.",
        "My export command for Ralvyn in Obsidian Loft changed from Save Page to Bundle Page.",
    ),
    "r21": _case(
        "correction",
        "Which alert tone is current for Sovrel in Junco Bay? Savrel is listening in as the observer.",
        2, "sound",
        "My alert tone for Sovrel in Junco Bay is Double Tap.",
        "My alert tone for Sovrel in Junco Bay changed from Double Tap to High Bell.",
        "My alert tone for Savrel in Junco Bay is Low Gong.",
    ),
    "r22": _case(
        "correction",
        "Elvern is handing over the reference slip. Read the updated warning phrase for Elvarn in Timber Arch, please.",
        3, "wording",
        "My warning phrase for Elvarn in Timber Arch is Leave Space.",
        "My warning phrase for Elvern in Timber Arch is Keep Left.",
        "My warning phrase for Elvarn in Timber Arch changed from Leave Space to Clear Walkway.",
        "My warning phrase for Elvarn in Stone Arch is Watch Step.",
    ),
    "r23": _case(
        "correction",
        "Give me the current approval step for Varnel in Plum Gate if the ledger still has one. Vernel's step was for the reference card.",
        None, None,
        "My approval step for Varnel in Plum Gate is Mark Page.",
        "My approval step for Vernel in Plum Gate is Sign Copy.",
        "I withdraw my approval step for Varnel in Plum Gate.",
    ),
    "r24": _case(
        "correction",
        "Which corrected border shape can I use for Trevon in Briar Dock? Trevan is the observer, and neither of the two amendments for Trevon has been settled.",
        None, None,
        "My border shape for Trevon in Briar Dock is Square.",
        "My border shape for Trevon in Briar Dock changed from Square to Oval.",
        "My border shape for Trevan in Briar Dock is Hexagon.",
        "My border shape for Trevon in Briar Dock changed from Square to Triangle.",
    ),
}


def cases(split):
    """Return a fresh mapping for the sealed evaluation split."""
    if split != "evaluation":
        raise KeyError(split)
    return deepcopy(_EVALUATION)
