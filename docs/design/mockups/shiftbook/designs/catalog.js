const groups = {new: 'New', previous: 'Originals'};
const catalog = {
  new: [
    {
      id: 'modern-generic', name: 'Modern Generic', feature: 'Workspace shortcuts', dark: true, colors: ['#060708', '#232428', '#5d6ad3'],
      idea: 'The editor and inspector share one surface. Sidebar shortcuts open search, Git history and the onboarding plan.'
    },
    {
      id: 'zaragoza', name: 'Zaragoza', feature: 'Charcoal canvas and file titles', dark: true, colors: ['#1e1e1e', '#8c8c8c', '#1590ff'],
      idea: 'Javi’s charcoal, gray and white separate file names from supporting text. Use the file heading to ask the agent a question, or switch files at the foot of the editor.',
      sources: [['Javi’s portfolio', 'https://www.javii.es/']]
    },
    {
      id: 'overprint', name: 'Overprint', feature: 'Fluorescent reference marks', dark: true, colors: ['#000000', '#f7ff00', '#f763f5'],
      idea: 'Fluorescent blocks identify the open tab, active entity and file references. Hover a dependency to locate the matching name in code.',
      sources: [['Kinetic typography', 'https://cdn.bestdesignsonx.com/amplify_video/2120894576604987392/vid/avc1/1900x2160/u-Vlsj3Ptp2Ykcas.mp4']]
    }
  ],
  previous: [
    {
      id: 'cove', name: 'Cove', feature: 'Highlighted folder path', colors: ['#2449cc', '#bcf5de', '#fff'],
      idea: 'A mint line traces the open file’s parent folders. The selected row flows into the editor.'
    },
    {
      id: 'plain', name: 'Plain', feature: 'Compact tabs', colors: ['#343438', '#e9e9eb', '#fff'],
      idea: 'Compact tabs and muted file names give the document more space. The open file and its parent folders keep their full contrast.'
    },
    {
      id: 'ember', name: 'Ember', feature: 'Lower status bar', dark: true, colors: ['#22262c', '#a3e6ce', '#ffb47f'],
      idea: 'Mint highlights strings and apricot marks names. The path and selection count sit below the editor.'
    },
    {
      id: 'original', name: 'Original', feature: 'Warm neutral workspace', colors: ['#2b3b3c', '#edeae4', '#f7f4ee'],
      idea: 'The active tab and primary actions share a dark background.'
    }
  ]
};
for (const [group, items] of Object.entries(catalog)) {
  for (const item of items) item.group = group;
}
const designs = Object.values(catalog).flat();
