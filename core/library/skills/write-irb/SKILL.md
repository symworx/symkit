---
name: write-irb
description: >
  Draft or revise a human-subjects submission from the study's written
  protocol. Initial application, modification, renewal or check-in,
  incident, or closure. The institution's IRB system is the submission.
  Not a review determination. Triggers: write IRB, IRB application,
  human subjects, consent form, protocol modification, continuing
  review, study closure, write-irb, /write-irb.
---

<!--
Copyright (c) 2026, Nathaniel T. Berry
Licensed under the Apache License, Version 2.0.
-->

# Write IRB

Scientific stance lives in the **`researcher`** agent and `aims-as-truth`.
The protocol, aims, and SAP say what the study does. Apply that here.

The institution's IRB system is the submission. A file in the study repo is
a working draft. Use that institution's form headings when the repo or the
human supplies them.

## Scope

**In:** narrative for one product — initial submission, modification,
renewal or check-in, incident, or closure — and a short list of attachments
still missing.

**Out:** certifying, choosing a review path, legal advice, and text that
contains participant identifiers.

## Do

1. Read the protocol, aims, and any SAP (`protocol.md` and `aims.md` under
   `docs/` or `documents/` when present). Read an existing IRB draft before
   changing language the IRB has already approved.
2. Use the product the human named. If they did not name one, draft the
   initial narrative and say so. Write to their path, or beside the protocol.
3. Write so a reviewer who does not have the grant can follow who is
   included, what happens to them, and how they are protected. Keep the
   design apart from the procedures (who, what, when, where, how).
4. Leave a blank where the protocol is silent, including population, risks,
   benefits, sites, compensation, personnel, and any consent waiver. A
   waiver, an exemption, and reliance on another IRB are findings the IRB
   makes. State a request plainly.
5. Treat recruitment materials, instruments, site letters, and consent or
   assent as attachments. Contact waits until the IRB has approved those
   materials. A later change to an approved text is a modification.
6. After approval, a change, renewal, incident, or closure is a new
   submission on the same study. Use a change only after it is approved,
   except a change made to remove an immediate hazard, which is reported
   promptly. The expiration or check-in date is the date on the approval
   letter. Human-subjects work stops if the required review is not approved
   by then.
7. List the human's remaining steps: certify (the PI, and the faculty
   advisor when the institution requires one), answer each stipulation in
   the section it points at, and finish contingencies before the work they
   name.

## Don't

- Invent procedures, populations, risks, sites, sample size, or a waiver.
- Mark the study exempt, expedited, convened-board, or not human subjects
  research.
- Describe collection as allowed before a formal approval, or before a
  formal determination that the work may begin.
- Copy another institution's question numbers, calendars, or office
  contacts into the draft.
- Put identifiers in the draft. Blank forms may sit with the protocol.
  See the data-handling rule.

## Output

1. **Product** — initial, modification, renewal or check-in, incident, or
   closure
2. **Draft** — section text for the form
3. **Open gaps** — blanks, and attachments that are still draft or missing
4. **Human steps** — certify, answer stipulations, finish contingencies.
   No claim that any of these are done.
