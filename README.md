# Obsidian Tagger
This is a simple script that allows you to add tags to your Obsidian files. Usually
these would obviously be Markdown (.md) files but since I use the excalidraw extension
they can also be Excalidraw files (.excalidraw.md). Reason for the distinction is
that tags are applied differently to the two formats

## Markdown
For markdown files I simply add and remove the Tags present in the first line
of the files.

### Examples
```bash
// add a tag
obs_tagger markdown add -t "excalidraw"
```

```bash
// delete a tag
obs_tagger markdown del -t "excalidraw"
```

## Excalidraw
Excalidraw Files have a specific section where to place the Tags

### Examples
```bash
// add a tag
obs_tagger excalidraw add -t "excalidraw"
```

```bash
// delete a tag
obs_tagger excalidraw del -t "excalidraw"
```
