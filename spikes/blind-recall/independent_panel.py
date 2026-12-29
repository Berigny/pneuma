"""Independently authored synthetic histories and scoring keys for E73."""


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


def _inventory(h, fields, subjects):
    """Record separately scoped properties for each item on a stock list."""
    for index, (name, place) in enumerate(subjects):
        for offset, (field, values) in enumerate(fields):
            value = values[(index + offset) % len(values)]
            h.note(f"My {field} for {name} in {place} is {value}.")


def _print_studio():
    h = _History()
    h.note("My apron colour for Pell in Rivermill is Mulberry.", source="apron")
    h.note("My roller material for Fenwick in Printroom is Beechwood.", source="roller")
    h.note("My stencil shape for Celandine in West Loft is Hexagon.", source="stencil")
    h.note("My blotter thickness for Sedge in Rivermill is three millimetres.", source="blotter")
    h.note("My ink tray finish for Quill in West Loft is Satin.", source="tray")

    h.note("My folder colour for Kestrel in Printroom is Vermilion.", source="folder")
    h.ask("What is my folder colour for Kestrel in Printroom?", "direct",
          answer="Vermilion", source="folder")
    _inventory(h, (
        ("newsprint weight", ("Light", "Standard", "Heavy")),
        ("bench height", ("seventy centimetres", "eighty centimetres")),
        ("drying line length", ("two metres", "three metres", "four metres")),
        ("ruler material", ("Brass", "Steel", "Bamboo")),
        ("packing twine colour", ("Grey", "Yellow", "Indigo")),
        ("sponge shape", ("Round", "Oval", "Square")),
        ("sketch paper texture", ("Smooth", "Rough")),
    ), (
        ("Aspen", "Bindery"), ("Bramble", "Pressroom"), ("Clover", "East Gallery"),
        ("Dahlia", "Bindery"), ("Elm", "Pressroom"), ("Flax", "East Gallery"),
        ("Gorse", "Bindery"), ("Hazel", "Pressroom"),
    ))

    h.note("My press lever material for Talus in West Loft is Maple.", source="lever")
    h.ask("What is my press lever material for Talus in West Loft?", "direct",
          answer="Maple", source="lever")
    _inventory(h, (
        ("ink knife length", ("twelve centimetres", "fifteen centimetres")),
        ("washing basin capacity", ("three litres", "five litres")),
        ("press mat thickness", ("four millimetres", "six millimetres")),
        ("registration pin size", ("Small", "Medium", "Large")),
        ("dust cover fabric", ("Linen", "Canvas", "Cotton")),
        ("paper wrap colour", ("Amber", "Cream", "White")),
        ("reserve table shape", ("Round", "Rectangular")),
    ), (
        ("Ilex", "Copper Room"), ("Juniper", "North Gallery"), ("Knotgrass", "Side Hall"),
        ("Lupin", "Copper Room"), ("Madder", "North Gallery"), ("Nettle", "Side Hall"),
        ("Orris", "Copper Room"), ("Poppy", "Side Hall"),
    ))

    h.note("My stamp shape for Bracken in Rivermill is Crescent.", source="stamp")
    h.ask("What is my stamp shape for Bracken in Rivermill?", "direct",
          answer="Crescent", source="stamp")
    _inventory(h, (
        ("galley tray depth", ("one centimetre", "two centimetres")),
        ("blending sheet size", ("Small", "Medium", "Large")),
        ("water jug capacity", ("one litre", "two litres")),
        ("masking strip width", ("one centimetre", "two centimetres", "five centimetres")),
        ("wax pencil hardness", ("Soft", "Firm")),
        ("scrap bin colour", ("Brown", "Black", "Grey")),
        ("shelf liner texture", ("Smooth", "Ribbed")),
    ), (
        ("Reed", "South Workshop"), ("Sorrel", "Lamp Room"), ("Thistle", "Archway"),
        ("Upland", "South Workshop"), ("Vetch", "Lamp Room"), ("Willow", "Archway"),
        ("Yarrow", "South Workshop"), ("Zinnia", "Archway"),
    ))

    h.ask("What is my apron colour for Pell in Rivermill?", "rare",
          answer="Mulberry", source="apron")
    h.note("My print rack colour for Wren in Gable is Maroon.", source="rack")
    h.note("My print rack clip colour for Wren in Gable is Celadon.", source="clip")
    h.ask("What is my print rack colour for Wren in Gable?", "component",
          answer="Maroon", source="rack", forbidden=("Celadon",))
    h.ask("What is my print rack clip colour for Wren in Gable?", "component",
          answer="Celadon", source="clip", forbidden=("Maroon",))

    h.ask("What is my roller material for Fenwick in Printroom?", "rare",
          answer="Beechwood", source="roller")
    h.note("My drying cabinet colour for Caper in Bindery is Crimson.")
    h.note("My drying cabinet capacity for Caper in Bindery is sixty sheets.",
           source="cabinet")
    h.ask("What is my drying cabinet capacity for Caper in Bindery?", "attribute",
          answer="sixty sheets", source="cabinet", forbidden=("Crimson",))

    h.note("My label colour for Larch in Rivermill is Magenta.", source="label")
    h.note("My label colour for Larch in Gable is Turquoise.")
    h.ask("What is my label colour for Larch in Rivermill?", "scope",
          answer="Magenta", source="label", forbidden=("Turquoise",))
    h.ask("What is my label colour for Larch?", "scope",
          forbidden=("Magenta", "Turquoise"))
    h.ask("What is my stencil shape for Celandine in West Loft?", "rare",
          answer="Hexagon", source="stencil")

    h.note("My mixing bowl colour for Cairn in Gable is Carmine.", source="bowl")
    h.ask("What shade did I put down for the mixing bowl marked Cairn in Gable?",
          "unfamiliar", answer="Carmine", source="bowl")
    h.ask("Where did I put the spare squeegee when I cleared the bench?", "unfamiliar")

    h.note("My registration card colour for Rowan in Printroom is Pink.")
    h.note("My registration card colour for Rowan in Printroom is Silver.")
    h.ask("What is my registration card colour for Rowan in Printroom?", "opposition",
          forbidden=("Pink", "Silver"))
    h.ask("What is my blotter thickness for Sedge in Rivermill?", "rare",
          answer="three millimetres", source="blotter")

    h.note("My ink label colour for Tern in Gable is Crimson.")
    h.note("My ink label colour for Tern in Gable changed from Crimson to Puce.")
    h.note("I confirm my ink label colour for Tern in Gable is Puce.", source="new-label")
    h.ask("What is my ink label colour for Tern in Gable?", "correction",
          answer="Puce", source="new-label", forbidden=("Crimson",))

    h.note("My paper lot code for Acorn in Bindery is Arrow.")
    h.note("My paper lot code for Acorn in Bindery changed from Arrow to Spool.")
    h.note("I confirm my paper lot code for Acorn in Bindery is Spool.")
    h.note("My paper lot code for Acorn in Bindery is Arrow.")
    h.ask("What is my paper lot code for Acorn in Bindery?", "correction",
          forbidden=("Arrow", "Spool"))
    h.ask("What is my ink tray finish for Quill in West Loft?", "rare",
          answer="Satin", source="tray")
    h.ask("What is my apron size for Pell in Rivermill?", "unsupported")

    h.note("My type case label for Vole in West Loft is Meridian.")
    h.note("The slip that gave the label for Vole was tucked into the wrong case.")
    h.ask("What is my type case label for Vole in West Loft?", "late",
          forbidden=("Meridian",))
    return h.result()


def _greenhouse():
    h = _History()
    h.note("My seed tin colour for Oriole in Fern House is Saffron.", source="tin")
    h.note("My marker material for Linnet in Glass Court is Porcelain.", source="marker")
    h.note("My hanging basket shape for Merle in Fern House is Teardrop.", source="basket")
    h.note("My watering can capacity for Kittiwake in Gravel Yard is seven litres.",
           source="can")
    h.note("My shade cloth colour for Waxwing in Glass Court is Écru.", source="cloth")

    h.note("My dibber handle material for Pipit in Gravel Yard is Ashwood.", source="dibber")
    h.ask("What is my dibber handle material for Pipit in Gravel Yard?", "direct",
          answer="Ashwood", source="dibber")
    _inventory(h, (
        ("potting tray width", ("thirty centimetres", "forty centimetres")),
        ("vine tie material", ("Hemp", "Jute", "Cotton")),
        ("seed sieve mesh", ("Fine", "Coarse")),
        ("grit scoop capacity", ("one litre", "two litres", "three litres")),
        ("training stake length", ("one metre", "two metres")),
        ("grafting tape colour", ("White", "Black", "Grey")),
        ("wick thickness", ("two millimetres", "five millimetres")),
    ), (
        ("Bluet", "North Bed"), ("Cowslip", "Gravel Walk"), ("Dittany", "Old Conservatory"),
        ("Eyebright", "North Bed"), ("Feverfew", "Gravel Walk"), ("Gentian", "Old Conservatory"),
        ("Harebell", "North Bed"), ("Iris", "Gravel Walk"),
    ))

    h.note("My propagator lid shape for Teal in Fern House is Dome.", source="lid")
    h.ask("What is my propagator lid shape for Teal in Fern House?", "direct",
          answer="Dome", source="lid")
    _inventory(h, (
        ("mulch tray depth", ("one centimetre", "three centimetres")),
        ("drip line diameter", ("four millimetres", "six millimetres")),
        ("plant caddy shape", ("Round", "Square", "Rectangular")),
        ("garden mesh weave", ("Fine", "Coarse")),
        ("glove fabric", ("Canvas", "Suede")),
        ("drain pan colour", ("White", "Brown", "Green")),
        ("bench shelf length", ("one metre", "two metres", "three metres")),
    ), (
        ("Jasmine", "Stone Annex"), ("Knapweed", "Potting Court"), ("Lilac", "South Border"),
        ("Mallow", "Stone Annex"), ("Narcissus", "Potting Court"), ("Oxalis", "South Border"),
        ("Primrose", "Stone Annex"), ("Restharrow", "South Border"),
    ))

    h.note("My seed envelope colour for Swift in Glass Court is Ochre.", source="envelope")
    h.ask("What is my seed envelope colour for Swift in Glass Court?", "direct",
          answer="Ochre", source="envelope")
    _inventory(h, (
        ("saucer diameter", ("eight centimetres", "ten centimetres")),
        ("leaf brush material", ("Sisal", "Nylon", "Bristle")),
        ("basket liner thickness", ("three millimetres", "six millimetres")),
        ("plant rail finish", ("Gloss", "Matte")),
        ("screen frame height", ("one metre", "two metres")),
        ("seed funnel shape", ("Conical", "Square")),
        ("compost pail colour", ("Yellow", "Blue", "Grey")),
    ), (
        ("Saxifrage", "Rose Walk"), ("Tansy", "Willow Shed"), ("Valerian", "South Bed"),
        ("Wallflower", "Rose Walk"), ("Yarrowleaf", "Willow Shed"), ("Zantedeschia", "South Bed"),
        ("Aster", "Rose Walk"), ("Bellflower", "South Bed"),
    ))

    h.ask("What is my seed tin colour for Oriole in Fern House?", "rare",
          answer="Saffron", source="tin")
    h.note("My hand fork colour for Heron in Gravel Yard is Copper.", source="fork")
    h.note("My hand fork grip colour for Heron in Gravel Yard is Moss.", source="grip")
    h.ask("What is my hand fork grip colour for Heron in Gravel Yard?", "component",
          answer="Moss", source="grip", forbidden=("Copper",))
    h.ask("What is my hand fork colour for Heron in Gravel Yard?", "component",
          answer="Copper", source="fork", forbidden=("Moss",))

    h.note("My rain barrel capacity for Dunlin in Glass Court is forty litres.", source="barrel")
    h.note("My rain barrel colour for Dunlin in Glass Court is Charcoal.")
    h.ask("What is my rain barrel capacity for Dunlin in Glass Court?", "attribute",
          answer="forty litres", source="barrel", forbidden=("Charcoal",))
    h.ask("What is my marker material for Linnet in Glass Court?", "rare",
          answer="Porcelain", source="marker")

    h.note("My tray colour for Shale in Lupin House is Lilac.")
    h.note("My tray colour in Shale in Lupin House is Apricot.")
    h.ask("What is my tray colour for Shale in Lupin House?", "scope",
          forbidden=("Lilac", "Apricot"))
    h.note("My tray colour for Shale in Stone Annex is Raspberry.", source="other-tray")
    h.ask("What is my tray colour for Shale in Stone Annex?", "scope",
          answer="Raspberry", source="other-tray", forbidden=("Lilac", "Apricot"))
    h.ask("What is my hanging basket shape for Merle in Fern House?", "rare",
          answer="Teardrop", source="basket")

    h.note("My frost cover fabric for Cormorant in Rose Walk is Muslin.", source="cover")
    h.ask("What did I say the frost cover marked Cormorant in Rose Walk was made from?",
          "unfamiliar", answer="Muslin", source="cover")
    h.ask("Which pot did I set aside for the next round of cuttings?", "unfamiliar")

    h.note("My grafting label colour for Osprey in Glass Court is Orchid.")
    h.note("My grafting label colour for Osprey in Glass Court is not Orchid.")
    h.ask("What is my grafting label colour for Osprey in Glass Court?", "opposition",
          forbidden=("Orchid",))
    h.ask("What is my watering can capacity for Kittiwake in Gravel Yard?", "rare",
          answer="seven litres", source="can")

    h.note("My rail marker code for Avocet in Fern House is Sprig.")
    h.note("My rail marker code for Avocet in Fern House changed from Sprig to Pebble.")
    h.note("I confirm my rail marker code for Avocet in Fern House is Pebble.", source="rail")
    h.ask("What is my rail marker code for Avocet in Fern House?", "correction",
          answer="Pebble", source="rail", forbidden=("Sprig",))

    h.note("My misting nozzle size for Snipe in Gravel Yard is Narrow.")
    h.note("My misting nozzle size for Snipe in Gravel Yard changed from Narrow to Wide.")
    h.note("I confirm my misting nozzle size for Snipe in Gravel Yard is Wide.")
    h.note("My misting nozzle size for Snipe in Gravel Yard is Narrow.")
    h.ask("What is my misting nozzle size for Snipe in Gravel Yard?", "correction",
          forbidden=("Narrow", "Wide"))
    h.ask("What is my shade cloth colour for Waxwing in Glass Court?", "rare",
          answer="Écru", source="cloth")
    h.ask("What is my seed tin capacity for Oriole in Fern House?", "unsupported")

    h.note("My humidity screen label for Redpoll in Potting Court is Bracken.")
    h.note("I have two screens marked Redpoll and may have read the spare.")
    h.ask("What is my humidity screen label for Redpoll in Potting Court?", "late",
          forbidden=("Bracken",))
    return h.result()


def histories():
    """Return fresh prompt lists and separate zero-based scoring keys."""
    return [_print_studio(), _greenhouse()]
