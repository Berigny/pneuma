"""Synthetic parallel questions at explicit book, chapter and verse addresses."""
import re

from source_choice import decide

# Controlled request forms only. No inferred translation, source equivalence
# or silent fallback to an adjacent address.
FORMS = {
    "en": ("What colour is the label of {name} in {place}?",
           "What does the label of {name} in {place} say?"),
    "el": ("Τι χρώμα έχει η ετικέτα του {name} στο {place};",
           "Τι γράφει η ετικέτα του {name} στο {place};"),
    "he": ("מה צבע התווית של {name} במקום {place}?",
           "מה כתוב בתווית של {name} במקום {place}?"),
}


def parallel(books, address, lang, question, suggestion):
    if address not in books or lang not in FORMS:
        return None
    for i, form in enumerate(FORMS[lang]):
        pattern = re.escape(form).replace(r"\{name\}", r"([A-Z][a-z]+)").replace(
            r"\{place\}", r"([A-Z][a-z]+)")
        match = re.fullmatch(pattern, question)
        if match:
            request = FORMS["en"][i].format(name=match[1], place=match[2])
            result = decide(repr(address), "retrieval", books[address], request, suggestion)
            return result["direct"]
    return None
