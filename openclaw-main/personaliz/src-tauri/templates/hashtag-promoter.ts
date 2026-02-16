import { Agent, Browser, Logger } from "@openclaw/core";

export default async function run(agent: Agent) {
    const logger = new Logger("Hashtag-Promoter");
    const browser = new Browser();

    await logger.info("📢 Starting Hashtag Promoter Agent...");

    try {
        // 1. Login
        await browser.goto("https://www.linkedin.com/feed/");
        const isLoggedIn = await browser.page.evaluate(() => !!document.querySelector(".global-nav__me-photo"));
        if (!isLoggedIn) {
            await logger.info("⚠️ Please log in to LinkedIn.");
            await browser.waitForSelector(".global-nav__me-photo", { timeout: 60000 });
        }

        // 2. Search for Hashtag
        const hashtag = "%23openclaw"; // #openclaw encoded
        await logger.info(`🔍 Searching for hashtag: ${hashtag}...`);
        await browser.goto(`https://www.linkedin.com/search/results/content/?keywords=${hashtag}`);

        // 3. Find latest post
        await browser.waitForSelector(".search-results-container");
        const posts = await browser.page.$$(".update-components-actor__container");

        if (posts.length === 0) {
            await logger.info("No recent posts found for this hashtag.");
            return;
        }

        await logger.info(`👀 Found ${posts.length} recent posts. Analyzing the first one...`);

        // 4. (Demo) Just highlight the first post to show we found it
        // In a real scenario, we would click 'Comment' and type a message.
        // For safety in this demo, we just scroll to it and log it.

        const firstPost = posts[0];
        await firstPost.scrollIntoView();
        await firstPost.evaluate((el) => el.style.border = "5px solid #00DD00"); // Highlight

        await logger.info("✨ Highlighted the latest post! Ready to engage.");
        await new Promise(resolve => setTimeout(resolve, 10000));

    } catch (error) {
        await logger.error("❌ Error:", error);
    } finally {
        await browser.close();
    }
}
