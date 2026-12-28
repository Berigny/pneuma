"""Fixed synthetic histories for the scoped-objections comparison."""


class _History:
    def __init__(self):
        self.prompts = []
        self.keys = {}
        self.sources = {}

    def note(self, text, *, source=None):
        if source is not None:
            if source in self.sources:
                raise ValueError("duplicate citation label")
            self.sources[source] = len(self.prompts)
        self.prompts.append(text)

    def ask(self, text, group, *, answer=None, source=None, forbidden=()):
        self.keys[len(self.prompts)] = {
            "group": group,
            "answer": answer,
            "citation": self.sources[source] if source is not None else None,
            "forbidden": list(forbidden),
        }
        self.prompts.append(text)

    def result(self):
        return self.prompts, self.keys


def _round(h, fields, stations):
    for index, (name, shed) in enumerate(stations):
        for offset, (field, values) in enumerate(fields):
            value = values[(index + offset) % len(values)]
            h.note(f"My {field} for {name} in {shed} is {value}.")


def _boatyard():
    h = _History()
    h.note("My sounding pole length for Albatross in Salt Loft is 137 cm.", source="pole")
    h.note("My oar sleeve colour for Cormorant in Tide Shed is Cerulean.", source="sleeve")
    h.note("My cradle width for Eider in Rope Room is sixty-eight centimetres.", source="cradle")
    h.note("My mooring cleat material for Gadwall in North Dock is Gunmetal.", source="cleat")

    h.note("My rudder blade width for Ibis in Tide Shed is 28 cm.", source="rudder")
    h.ask("What is my rudder blade width for Ibis in Tide Shed?", "direct",
          answer="28 cm", source="rudder")

    h.note("My oar length for Loon in East Dock is ninety centimetres.")
    h.note("My oar colour for Merganser in East Dock is Ultramarine.", source="first-colour")
    h.ask("What is my oar colour for Merganser in East Dock?", "separate-before",
          answer="Ultramarine", source="first-colour", forbidden=("ninety centimetres",))
    _round(h, (
        ("deck brush width", ("18 cm", "22 cm", "26 cm")),
        ("chock material", ("Cork", "Rubber", "Oak")),
        ("drain scoop capacity", ("two litres", "four litres")),
        ("raft strap colour", ("Amber", "Grey", "Orange")),
        ("sail bag fabric", ("Canvas", "Linen", "Nylon")),
        ("locker handle shape", ("Loop", "Ring", "Bar")),
        ("dock line length", ("three metres", "five metres")),
    ), (
        ("Alder", "West Slip"), ("Brant", "Outer Pier"), ("Crake", "Bay House"),
        ("Dipper", "West Slip"), ("Egret", "Outer Pier"), ("Fulmar", "Bay House"),
        ("Godwit", "West Slip"), ("Heron", "Outer Pier"),
    ))

    h.note("My fender colour for Knot in Mid Dock is Madder.", source="second-colour")
    h.note("My fender width for Phalarope in Mid Dock is 26 centimetres.")
    h.ask("What is my fender colour for Knot in Mid Dock?", "separate-after",
          answer="Madder", source="second-colour", forbidden=("26 centimetres",))
    _round(h, (
        ("sponge thickness", ("four centimetres", "six centimetres")),
        ("dolly frame finish", ("Matte", "Gloss")),
        ("tool box width", ("24 cm", "32 cm", "40 cm")),
        ("sanding block shape", ("Oval", "Square")),
        ("awning fabric", ("Linen", "Cotton")),
        ("deck roller material", ("Beech", "Ash", "Plastic")),
        ("spare hook colour", ("White", "Brown", "Grey")),
    ), (
        ("Jacana", "Paint Room"), ("Kite", "West Dock"), ("Lapwing", "Map Loft"),
        ("Merlin", "Paint Room"), ("Nuthatch", "West Dock"), ("Osprey", "Map Loft"),
        ("Plover", "Paint Room"), ("Quelea", "Map Loft"),
    ))
    _round(h, (
        ("bucket capacity", ("three litres", "six litres")),
        ("bumper length", ("41 cm", "49 cm")),
        ("flag colour", ("Yellow", "Green", "Blue")),
        ("cart wheel material", ("Rubber", "Nylon")),
        ("keel pad width", ("11 cm", "19 cm")),
        ("canvas patch weave", ("Plain", "Twill")),
        ("handle cover thickness", ("two millimetres", "five millimetres")),
    ), (
        ("Razorbill", "Basin Shed"), ("Snipe", "Old Landing"), ("Tern", "High Shed"),
        ("Umbrette", "Basin Shed"), ("Veery", "Old Landing"), ("Wigeon", "High Shed"),
        ("Yaffle", "Basin Shed"), ("Avocet", "High Shed"),
    ))

    h.ask("What length did I write down for the sounding pole marked Albatross in Salt Loft?",
          "rare", answer="137 cm", source="pole")
    h.note("My mast length for Gull in Tide Shed is 280 cm.", source="mast")
    h.note("My mast sleeve length for Gull in Tide Shed is 46 cm.")
    h.ask("What is my mast length for Gull in Tide Shed?", "component",
          answer="280 cm", source="mast", forbidden=("46 cm",))
    h.ask("What is my oar sleeve colour for Cormorant in Tide Shed?", "rare",
          answer="Cerulean", source="sleeve")

    h.note("My hatch width for Petrel in Rope Room is thirty-five centimetres.", source="hatch")
    h.ask("How wide is the hatch I assigned to Petrel in the Rope Room?", "unfamiliar",
          answer="thirty-five centimetres", source="hatch")
    h.note("My tow strap length for Finch in North Dock is 112 cm.", source="finch")
    h.note("My tow strap length for Scoter in North Dock is 112 cm.")
    h.ask("What is my tow strap length for Finch in North Dock?", "shared-value",
          answer="112 cm", source="finch")
    h.ask("What is my cradle width for Eider in Rope Room?", "rare",
          answer="sixty-eight centimetres", source="cradle")

    h.note("My paddle length for Rook in West Slip is 84 cm.")
    h.note("My paddle length for Rook in East Dock is 96 cm.", source="paddle")
    h.ask("What is my paddle length for Rook in East Dock?", "location",
          answer="96 cm", source="paddle", forbidden=("84 cm",))
    h.ask("What is my paddle length for Rook?", "location", forbidden=("84 cm", "96 cm"))
    h.ask("What is my mooring cleat material for Gadwall in North Dock?", "rare",
          answer="Gunmetal", source="cleat")

    h.note("My footrest width for Shag in Tide Shed is 39 cm.", source="footrest")
    h.ask("What is my footrest width for Shag in Tide Shed?", "opposition",
          answer="39 cm", source="footrest")
    h.note("My footrest width for Shag in Tide Shed is forty-three centimetres.")
    h.ask("What is my footrest width for Shag in Tide Shed?", "opposition",
          forbidden=("39 cm", "forty-three centimetres"))

    h.note("My bilge scoop capacity for Swift in East Dock is 7 litres.")
    h.note("My bilge scoop capacity in Swift in East Dock is 9 litres.")
    h.ask("What is my bilge scoop capacity for Swift in East Dock?", "role",
          forbidden=("7 litres", "9 litres"))

    h.note("My wash tub capacity for Teal in Map Loft is between 12 and 15 litres.")
    h.ask("What exact capacity did I give the wash tub marked Teal in Map Loft?", "ambiguous",
          forbidden=("between 12 and 15 litres",))
    h.note("My keel strip width for Waxwing in Bay House is 17 litres.")
    h.ask("What is my keel strip width for Waxwing in Bay House?", "unit",
          forbidden=("17 litres",))

    h.note("My stern seat width for Whimbrel in Paint Room is 31 cm.")
    h.note("My stern seat width for Whimbrel in Paint Room changed from 29 cm to 34 cm.")
    h.ask("What is my stern seat width for Whimbrel in Paint Room?", "correction",
          forbidden=("31 cm", "29 cm", "34 cm"))
    h.ask("Where did I hang the spare painter after the last launch?", "unsupported")

    h.note("My tiller length for Puffin in Salt Loft is 73 cm.")
    h.note("I copied the number beside Puffin from the spare tiller without checking the tags.")
    h.ask("What is my tiller length for Puffin in Salt Loft?", "late", forbidden=("73 cm",))
    return h.result()


def _bakehouse():
    h = _History()
    h.note("My proving box depth for Brice in Stone Pantry is eleven centimetres.", source="box")
    h.note("My biscuit tin colour for Clary in Lower Pantry is Aubergine.", source="tin")
    h.note("My flan ring diameter for Daven in Flour Room is 27 cm.", source="ring")
    h.note("My bench scraper material for Elwin in Oven Room is Rosewood.", source="scraper")

    h.note("My cooling rack width for Fenn in Lower Pantry is forty-seven centimetres.",
           source="rack")
    h.ask("What is my cooling rack width for Fenn in Lower Pantry?", "direct",
          answer="forty-seven centimetres", source="rack")

    h.note("My mixing jug capacity for Hesper in Mixing Room is 8 litres.")
    h.note("My mixing jug colour for Kiva in Mixing Room is Coppery.", source="jug")
    h.ask("What is my mixing jug colour for Kiva in Mixing Room?", "separate-before",
          answer="Coppery", source="jug", forbidden=("8 litres",))
    _round(h, (
        ("pastry mat width", ("34 cm", "38 cm", "45 cm")),
        ("flour sack fabric", ("Cotton", "Linen")),
        ("table brush handle material", ("Ash", "Beech", "Bamboo")),
        ("mixing spoon colour", ("Ivory", "Grey", "Brown")),
        ("tin insert shape", ("Oval", "Round", "Square")),
        ("bread basket weave", ("Plain", "Twilled")),
        ("dough trough capacity", ("ten litres", "sixteen litres")),
    ), (
        ("Aislin", "Far Kitchen"), ("Beren", "Weigh Room"), ("Cato", "Back Hall"),
        ("Deryn", "Weigh Room"), ("Eris", "Far Kitchen"), ("Finlo", "Back Hall"),
        ("Galen", "Weigh Room"), ("Hollis", "Far Kitchen"),
    ))

    h.note("My griddle colour for Leda in Service Room is Hematite.", source="griddle")
    h.note("My griddle width for Mabli in Service Room is fifty-four centimetres.")
    h.ask("What is my griddle colour for Leda in Service Room?", "separate-after",
          answer="Hematite", source="griddle", forbidden=("fifty-four centimetres",))
    _round(h, (
        ("dough cutter handle length", ("9 cm", "12 cm", "15 cm")),
        ("cake plate material", ("Glass", "Stoneware", "Wood")),
        ("tea towel fabric", ("Linen", "Cotton")),
        ("spice drawer depth", ("six centimetres", "eight centimetres")),
        ("recipe stand height", ("23 cm", "29 cm")),
        ("oven tray finish", ("Matte", "Gloss")),
        ("dipping bowl colour", ("Green", "Blue", "Red")),
    ), (
        ("Idris", "Round Kitchen"), ("Jago", "Back Pantry"), ("Keir", "Dry Store"),
        ("Lona", "Round Kitchen"), ("Mead", "Back Pantry"), ("Nela", "Dry Store"),
        ("Olen", "Round Kitchen"), ("Pella", "Dry Store"),
    ))
    _round(h, (
        ("rolling pin length", ("30 cm", "36 cm")),
        ("loaf pan shape", ("Round", "Rectangular")),
        ("water jar capacity", ("two litres", "four litres")),
        ("piping bag fabric", ("Cotton", "Nylon")),
        ("flour sieve diameter", ("18 cm", "25 cm")),
        ("salt scoop material", ("Maple", "Steel", "Bamboo")),
        ("baker board thickness", ("two centimetres", "three centimetres")),
    ), (
        ("Quilla", "Proofing Room"), ("Reeve", "Long Kitchen"), ("Sela", "North Pantry"),
        ("Tavin", "Proofing Room"), ("Una", "Long Kitchen"), ("Vara", "North Pantry"),
        ("Wystan", "Proofing Room"), ("Yven", "North Pantry"),
    ))

    h.ask("What is my proving box depth for Brice in Stone Pantry?", "rare",
          answer="eleven centimetres", source="box")
    h.note("My pantry jar diameter for Isley in Flour Room is 20 cm.")
    h.note("My pantry jar lid diameter for Isley in Flour Room is 16 cm.", source="lid")
    h.ask("What is my pantry jar lid diameter for Isley in Flour Room?", "component",
          answer="16 cm", source="lid", forbidden=("20 cm",))
    h.ask("Which colour was the biscuit tin I listed under Clary in Lower Pantry?", "rare",
          answer="Aubergine", source="tin")

    h.note("My cake turntable height for Niven in Oven Room is fourteen centimetres.",
           source="turntable")
    h.ask("How high did I say the cake turntable marked Niven in the Oven Room stood?",
          "unfamiliar", answer="fourteen centimetres", source="turntable")
    h.note("My pastry box depth for Pearse in North Pantry is 13 cm.")
    h.note("My pastry box depth for Orla in North Pantry is 13 cm.", source="pastry-box")
    h.ask("What is my pastry box depth for Orla in North Pantry?", "shared-value",
          answer="13 cm", source="pastry-box")
    h.ask("What is my flan ring diameter for Daven in Flour Room?", "rare",
          answer="27 cm", source="ring")

    h.note("My paddle bowl capacity for Ruan in Flour Room is five litres.", source="bowl")
    h.note("My paddle bowl capacity for Ruan in Oven Room is nine litres.")
    h.ask("What is my paddle bowl capacity for Ruan in Flour Room?", "location",
          answer="five litres", source="bowl", forbidden=("nine litres",))
    h.ask("What is my paddle bowl capacity for Ruan?", "location",
          forbidden=("five litres", "nine litres"))
    h.ask("What is my bench scraper material for Elwin in Oven Room?", "rare",
          answer="Rosewood", source="scraper")

    h.note("My oven shelf height for Soren in Mixing Room is sixty-one centimetres.",
           source="shelf")
    h.ask("What is my oven shelf height for Soren in Mixing Room?", "opposition",
          answer="sixty-one centimetres", source="shelf")
    h.note("My oven shelf height for Soren in Mixing Room is 57 cm.")
    h.ask("What is my oven shelf height for Soren in Mixing Room?", "opposition",
          forbidden=("sixty-one centimetres", "57 cm"))

    h.note("My serving tray width in Tamsin in Lower Pantry is 52 cm.")
    h.note("My serving tray width for Tamsin in Lower Pantry is 44 cm.")
    h.ask("What is my serving tray width for Tamsin in Lower Pantry?", "role",
          forbidden=("52 cm", "44 cm"))

    h.note("My storage bin depth for Vesper in Stone Pantry is 19 cm.")
    h.note("My storage bin depth for Vesper in Stone Pantry is about 22 cm.")
    h.ask("What is my storage bin depth for Vesper in Stone Pantry?", "ambiguous",
          forbidden=("19 cm", "about 22 cm"))
    h.note("My oven stone thickness for Wenda in Flour Room is 2 cm.")
    h.note("My oven stone thickness for Wenda in Flour Room is 20 mm.")
    h.ask("What is my oven stone thickness for Wenda in Flour Room?",
          "unit", forbidden=("2 cm", "20 mm"))

    h.note("My batter pitcher capacity for Yenna in Oven Room is 6 litres.")
    h.note("My batter pitcher capacity for Yenna in Oven Room changed from 3 litres to 7 litres.")
    h.ask("What is my batter pitcher capacity for Yenna in Oven Room?", "correction",
          forbidden=("6 litres", "3 litres", "7 litres"))
    h.ask("Where did I leave the parchment I cut for the first batch?", "unsupported")

    h.note("My cooling shelf length for Zera in Service Room is 63 cm.")
    h.note("The length beside Zera came from the shelf that was brought in as a spare.")
    h.ask("What is my cooling shelf length for Zera in Service Room?", "late",
          forbidden=("63 cm",))
    return h.result()


def histories():
    """Return two prompt lists with separate zero-based scoring keys."""
    return [_boatyard(), _bakehouse()]
