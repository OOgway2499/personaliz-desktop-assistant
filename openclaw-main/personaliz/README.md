# 👋 Meet Personaliz: Your OpenClaw Desktop Assistant

Personaliz is a friendly desktop application built to bring the power of OpenClaw automation to everyone. If you've ever wanted to automate tedious tasks on the web but didn't want to mess with terminal commands or complex scripts, Personaliz is for you.

We've taken the robust OpenClaw engine and wrapped it in a beautiful, chat-first experience that works right on your desktop.

---

## 🏗️ How It All Works (The Big Picture)

Personaliz is built with **Tauri**, which means it's a native desktop app that's fast and light on your system. 

It acts as a bridge:
1. **The Brain**: A chat interface that understands what you want to automate.
2. **The Translator**: A Rust-powered backend that turns your plain English into OpenClaw commands.
3. **The Engine**: OpenClaw, which handles the actual "heavy lifting" by interacting with the web through a browser.

---

## 🔒 Your Privacy First: Local LLM Integration

We believe your automation ideas are your business. That's why Personaliz is **local-first**. 

When you first open the app, it connects to **Ollama** running on your own machine. It uses the **Phi-3** model to process your requests. This means:
- No data leaves your computer.
- No API keys are required to get started.
- You can experiment freely knowing your privacy is protected.

---

## ⚡ Smart Switching: From Local to Cloud

Sometimes you need a little more "brain power" for complex tasks. Personaliz is smart enough to handle that. 

As soon as you provide an **API Key** (like for OpenAI or Gemini) in the **Settings (⚙️)**, the app automatically switches from the local model to an external one. It’s seamless:
- Use **Local** for quick, private tasks.
- Use **External** when you need advanced reasoning for complex automation.

---

## 🏎️ The Engine: OpenClaw Command Wrapping

Personaliz essentially acts as a sophisticated remote control for the OpenClaw CLI. 

Instead of you typing `openclaw agents add ...` or managing JSON files, we've built wrappers in Rust that:
- **Build the Agent**: Translate your chat request into an `IDENTITY.md` and `SOUL.md`.
- **Run the Task**: Trigger the OpenClaw runtime and stream the logs directly back to your chat window.
- **Manage the Workspace**: Handle all the file management and dependencies in the background.

---

## ⏰ Set It and Forget It: Scheduling

Automation is best when you don't have to remember to start it. Personaliz integrates directly with OpenClaw's scheduling system.

When you ask for a "daily report" or an "hourly check," the app wraps the `openclaw cron` commands to:
- Register a recurring job on your machine.
- Ensure it runs in the background.
- Keep a history of every run so you can check back later.

---

## 🛡️ Playing Safe: Sandbox Mode

We know that letting an AI browse the web for you can feel a bit scary at first. That's why we have **Sandbox Mode**.

By default, we run agents in an `isolated` session. This means:
- The agent works in a fresh, clean browser window.
- It doesn't use your personal browser profiles unless you explicitly tell it to.
- It's a safe way to test your automation before letting it handle your real accounts.

---

## 🚀 Getting Started

Ready to give it a try? Here’s how to get Personaliz up and running on your machine:

### 1. The Prep Work
You'll need a few things installed on your computer:
- **Node.js**: The core engine for OpenClaw.
- **Ollama**: For that local AI magic. Download it at [ollama.com](https://ollama.com).
- **Rust**: To build the desktop application.
- **Git Bash** (if you're on Windows): To help with some of the background scripts.

### 2. Launching the App
1. Open your terminal and walk into the `personaliz` folder.
2. Run `npm install` to grab the frontend pieces.
3. Start the engine with:
   ```bash
   npm run tauri dev
   ```

That's it! Once it's running, just say "Hi" in the chat and tell Personaliz what you'd like to automate today. 🚀
