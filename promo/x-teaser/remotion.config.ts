import { Config } from "@remotion/cli/config";

Config.setVideoImageFormat("jpeg");
Config.setJpegQuality(96);
Config.setOverwriteOutput(true);
if (process.env.PROMO_BROWSER) Config.setBrowserExecutable(process.env.PROMO_BROWSER);
