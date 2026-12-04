import { test, expect } from '@playwright/test';

test('capture UI screenshots', async ({ page }) => {
  await page.goto('http://127.0.0.1:5173/', { waitUntil: 'networkidle' });
  await page.waitForTimeout(1000);

  // Check if Setup Wizard is open
  const wizardVisible = await page.locator('text=Choose your language').isVisible();

  if (wizardVisible) {
    await page.screenshot({ path: 'docs/screenshots/wizard-step1-language.png', fullPage: true });
    await page.click('button[role="radio"]:has-text("English")');
    await page.click('button:has-text("Continue")');
    await page.waitForTimeout(500);

    await page.screenshot({ path: 'docs/screenshots/wizard-step2-ram.png', fullPage: true });
    await page.click('button:has-text("Continue")');
    await page.waitForTimeout(500);

    await page.screenshot({ path: 'docs/screenshots/wizard-step3-license.png', fullPage: true });
    await page.click('button:has-text("Accept")');
    await page.waitForTimeout(1000);
  }

  // Main UI after wizard
  await page.waitForSelector('[data-testid="dropzone"], .dropzone, button:has-text("Choose"), h1', { timeout: 15000 });
  await page.screenshot({ path: 'docs/screenshots/main-dropzone.png', fullPage: true });

  // Try to process an image if file input exists
  const fileInput = await page.locator('input[type="file"]').first();
  if (await fileInput.count()) {
    await fileInput.setInputFiles('tests/fixtures/baju1.jpg');
    await page.waitForTimeout(5000);
    await page.screenshot({ path: 'docs/screenshots/comparison-slider.png', fullPage: true });
  }

  // Settings modal
  const settingsBtn = await page.locator('button:has-text("Settings"), [aria-label="Settings"]').first();
  if (await settingsBtn.count()) {
    await settingsBtn.click();
    await page.waitForTimeout(500);
    await page.screenshot({ path: 'docs/screenshots/settings-modal.png', fullPage: true });
  }
});
