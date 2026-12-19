// The actions the workflows may use, each pinned to the commit of an exact release, after Ranch's
// (resolved read-only: `gh api repos/<owner>/<repo>/git/ref/tags/<tag>`, an annotated tag
// dereferenced). workflows.test.mjs holds every workflow to it. To bump an action: resolve the new
// tag's commit, change it here and in the workflows, in one commit.
export const PINS = {
  "actions/checkout": ["3d3c42e5aac5ba805825da76410c181273ba90b1", "v7.0.1"],
  "actions/setup-node": ["949feb2413d6458794dcd2491c4babbbce0c15c1", "v7.1.0"],
  "pnpm/action-setup": ["73e46992e05b19abd31f2f3c20e0e7370d762115", "v6.1.1"],
  "Swatinem/rust-cache": ["d1527c8f67ef9af357290475d4af4b0fab8f12e0", "v2.9.3"],
  "actions/upload-artifact": ["cf430e030ddbb5b0abf93d22962f4752f3646cd9", "v7.0.2"],
  "actions/cache": ["55cc8345863c7cc4c66a329aec7e433d2d1c52a9", "v6.1.0"],
  "actions/download-artifact": ["9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8.0.2"],
  "actions/attest-build-provenance": ["4d101475d8b20a2381f78447822ac1eab6504dd8", "v4.2.2"],
};
