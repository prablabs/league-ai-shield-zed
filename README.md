# League AI Shield for Zed

Shows the same warnings as the League AI Shield extension for VS Code: .env secrets in plain text that AI assistants can open, secrets written in code, and risky MCP settings. On a .env warning, the quick fix adds .env and key files to the ignore lists of Cursor, Windsurf, Gemini, JetBrains AI, Aider and Claude Code.

It runs the language server of the League AI Shield command line tool, `league-ai-shield`, which you install yourself: the extension uses the copy on your PATH and downloads nothing. A copy inside the open project is never used. Without the tool, Zed shows a message saying it is missing. Files are checked locally; nothing is sent anywhere. Secret values are never shown, only where they are and what kind they are.

The encrypted vault and the terminal with your secrets are in the VS Code extension only.

## Licence

The code of this Zed extension is released under the MIT licence (see LICENSE.txt). The `league-ai-shield` language server it runs is a separate program with its own licence terms.
