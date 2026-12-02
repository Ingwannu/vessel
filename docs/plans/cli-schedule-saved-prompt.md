# Saved prompt selection in CLI schedules

The schedule create and edit commands can copy text from a saved prompt
on the connected node. The CLI uses the same name, ID and ambiguity rules
as `vessel prompt show`. It passes the selected text through the existing
schedule definition and validation path. The flag conflicts with inline
and file prompt arguments.

A stored prompt can also have its own launch spec. Selecting its text
leaves the schedule target under the existing target flags. A live link
to the saved prompt would allow edits or deletion to alter the text of an
unattended schedule and add a lookup and failure case to every run.
Snapshotting the text at create or edit keeps subsequent runs consistent
with what the person saved. A person can select the prompt again to use
its latest text.

Verify through `vessel schedule create|edit --saved-prompt <name-or-id>`
with the CLI automation fixture. The fixture uses a paused schedule,
updates and deletes the saved prompt, and inspects the stored schedule
without running it.
