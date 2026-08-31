import { mount } from "svelte";
import GalleryHarness from "./GalleryHarness.svelte";
import "../../src/global.css";

mount(GalleryHarness, { target: document.getElementById("app") });
