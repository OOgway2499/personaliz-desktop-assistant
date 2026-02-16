import { Agent, Browser, Logger } from "@openclaw/core";

export default async function run(agent: Agent) {
    const logger = new Logger("Trending-LinkedIn");
    const browser = new Browser();

    await logger.info("🚀 Starting Trending LinkedIn Agent...");

    try {
        // 1. Login to LinkedIn (assuming cookies are saved or interactive login)
        await logger.info("🔑 Logging into LinkedIn...");
        await browser.goto("https://www.linkedin.com/login");

        // Check if we are already logged in
        const isLoggedIn = await browser.page.evaluate(() => !!document.querySelector(".global-nav__me-photo"));
        if (!isLoggedIn) {
            await logger.info("⚠️ Not logged in. Please log in manually in the browser window.");
            // Wait for user to login manually - simplest way for demo without handling credentials securely here yet
            await browser.waitForSelector(".global-nav__me-photo", { timeout: 60000 });
        }
        await logger.info("✅ Logged in!");

        // 2. Find Trending "OpenClaw" Topic via GitHub
        await logger.info("📰 Searching GitHub for 'OpenClaw'...");
        await browser.goto("https://github.com/search?q=openclaw&type=repositories");

        await browser.waitForSelector(".search-title a", { timeout: 5000 }).catch(() => null); // Wait for results

        // Scrape the first result
        const topStory = await browser.page.evaluate(() => {
            const firstResult = document.querySelector(".search-title a");
            if (firstResult) {
                return {
                    title: (firstResult as HTMLElement).innerText,
                    link: (firstResult as HTMLAnchorElement).href
                };
            }
            return {
                title: "OpenClaw Main Repository",
                link: "https://github.com/openclaw/openclaw"
            };
        });

        await logger.info(`🔥 Found trending repo: "${topStory.title}"`);

        // 3. Draft LinkedIn Post
        await logger.info("✍️ Drafting LinkedIn post...");
        await browser.goto("https://www.linkedin.com/feed/");

        // Click "Start a post"
        await browser.click("button.share-box-feed-entry__trigger");
        await browser.waitForSelector(".share-creation-state__text-editor");

        const postContent = `🚀 Tech Trend Alert!\n\nJust saw this interesting discussion: "${topStory.title}"\n\nCheck it out here: ${topStory.link}\n\n#tech #trending #openclaw #automation`;

        // Type content
        await browser.type(".share-creation-state__text-editor", postContent);
        await logger.info("📝 Post drafted. Waiting for user approval...");

        // 4. Wait for Approval (Interactive Demo)
        // In a real headless mode, we'd send a notification. 
        // For this desktop demo, we leave the window open for the user to click "Post".

        await logger.info("🛑 PAUSED: Review the post in the browser and click 'Post' if it looks good.");
        await new Promise(resolve => setTimeout(resolve, 30000)); // Keep browser open for 30s

    } catch (error) {
        await logger.error("❌ Error running agent:", error);
    } finally {
        await browser.close();
    }
}
