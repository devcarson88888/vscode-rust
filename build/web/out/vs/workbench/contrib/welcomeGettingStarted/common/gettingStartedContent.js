import themePickerContent from "./media/theme_picker.js";
import themePickerSmallContent from "./media/theme_picker_small.js";
import notebookProfileContent from "./media/notebookProfile.js";
import { localize } from "../../../../nls.js";
import { Codicon } from "../../../../base/common/codicons.js";
import { registerIcon } from "../../../../platform/theme/common/iconRegistry.js";
import { NotebookSetting } from "../../notebook/common/notebookCommon.js";
import { CONTEXT_ACCESSIBILITY_MODE_ENABLED } from "../../../../platform/accessibility/common/accessibility.js";
import product from "../../../../platform/product/common/product.js";
const defaultChat = {
  documentationUrl: product.defaultChatAgent?.documentationUrl ?? "",
  provider: product.defaultChatAgent?.provider ?? { default: { name: "" } },
  publicCodeMatchesUrl: product.defaultChatAgent?.publicCodeMatchesUrl ?? "",
  termsStatementUrl: product.defaultChatAgent?.termsStatementUrl ?? "",
  privacyStatementUrl: product.defaultChatAgent?.privacyStatementUrl ?? ""
};
function copilotSettingsMessage(manageSettingsUrl) {
  return localize({ key: "settings", comment: ['{Locked="["}', '{Locked="]({0})"}', '{Locked="]({1})"}'] }, "{0} Copilot may show [public code]({1}) suggestions and use your data to improve the product. You can change these [settings]({2}) anytime.", defaultChat.provider.default.name, defaultChat.publicCodeMatchesUrl, manageSettingsUrl);
}
class GettingStartedContentProviderRegistry {
  constructor() {
    this.providers = /* @__PURE__ */ new Map();
  }
  registerProvider(moduleId, provider) {
    this.providers.set(moduleId, provider);
  }
  getProvider(moduleId) {
    return this.providers.get(moduleId);
  }
}
const gettingStartedContentRegistry = new GettingStartedContentProviderRegistry();
async function moduleToContent(resource) {
  if (!resource.query) {
    throw new Error("Getting Started: invalid resource");
  }
  const query = JSON.parse(resource.query);
  if (!query.moduleId) {
    throw new Error("Getting Started: invalid resource");
  }
  const provider = gettingStartedContentRegistry.getProvider(query.moduleId);
  if (!provider) {
    throw new Error(`Getting Started: no provider registered for ${query.moduleId}`);
  }
  return provider();
}
gettingStartedContentRegistry.registerProvider("vs/workbench/contrib/welcomeGettingStarted/common/media/theme_picker", themePickerContent);
gettingStartedContentRegistry.registerProvider("vs/workbench/contrib/welcomeGettingStarted/common/media/theme_picker_small", themePickerSmallContent);
gettingStartedContentRegistry.registerProvider("vs/workbench/contrib/welcomeGettingStarted/common/media/notebookProfile", notebookProfileContent);
gettingStartedContentRegistry.registerProvider("vs/workbench/contrib/welcomeGettingStarted/common/media/empty", () => "");
const setupIcon = registerIcon("getting-started-setup", Codicon.zap, localize("getting-started-setup-icon", "Icon used for the setup category of welcome page"));
const beginnerIcon = registerIcon("getting-started-beginner", Codicon.lightbulb, localize("getting-started-beginner-icon", "Icon used for the beginner category of welcome page"));
const startEntries = [
  {
    id: "welcome.showNewFileEntries",
    title: localize("gettingStarted.newFile.title", "New File..."),
    description: localize("gettingStarted.newFile.description", "Open a new untitled text file, notebook, or custom editor."),
    icon: Codicon.newFile,
    content: {
      type: "startEntry",
      command: "command:welcome.showNewFileEntries"
    }
  },
  {
    id: "topLevelOpenMac",
    title: localize("gettingStarted.openMac.title", "Open..."),
    description: localize("gettingStarted.openMac.description", "Open a file or folder to start working"),
    icon: Codicon.folderOpened,
    when: "!isWeb && isMac",
    content: {
      type: "startEntry",
      command: "command:workbench.action.files.openFileFolder"
    }
  },
  {
    id: "topLevelOpenFile",
    title: localize("gettingStarted.openFile.title", "Open File..."),
    description: localize("gettingStarted.openFile.description", "Open a file to start working"),
    icon: Codicon.goToFile,
    when: "isWeb || !isMac",
    content: {
      type: "startEntry",
      command: "command:workbench.action.files.openFile"
    }
  },
  {
    id: "topLevelOpenFolder",
    title: localize("gettingStarted.openFolder.title", "Open Folder..."),
    description: localize("gettingStarted.openFolder.description", "Open a folder to start working"),
    icon: Codicon.folderOpened,
    when: "!isWeb && !isMac",
    content: {
      type: "startEntry",
      command: "command:workbench.action.files.openFolder"
    }
  },
  {
    id: "topLevelOpenFolderWeb",
    title: localize("gettingStarted.openFolder.title", "Open Folder..."),
    description: localize("gettingStarted.openFolder.description", "Open a folder to start working"),
    icon: Codicon.folderOpened,
    when: "!openFolderWorkspaceSupport && workbenchState == 'workspace'",
    content: {
      type: "startEntry",
      command: "command:workbench.action.files.openFolderViaWorkspace"
    }
  },
  {
    id: "topLevelGitClone",
    title: localize("gettingStarted.topLevelGitClone.title", "Clone Git Repository..."),
    description: localize("gettingStarted.topLevelGitClone.description", "Clone a remote repository to a local folder"),
    when: "config.git.enabled && !git.missing",
    icon: Codicon.sourceControl,
    content: {
      type: "startEntry",
      command: "command:git.clone"
    }
  },
  {
    id: "topLevelGitOpen",
    title: localize("gettingStarted.topLevelGitOpen.title", "Open Repository..."),
    description: localize("gettingStarted.topLevelGitOpen.description", "Connect to a remote repository or pull request to browse, search, edit, and commit"),
    when: "workspacePlatform == 'webworker'",
    icon: Codicon.sourceControl,
    content: {
      type: "startEntry",
      command: "command:remoteHub.openRepository"
    }
  },
  {
    id: "topLevelRemoteOpen",
    title: localize("gettingStarted.topLevelRemoteOpen.title", "Connect to..."),
    description: localize("gettingStarted.topLevelRemoteOpen.description", "Connect to remote development workspaces."),
    when: "!isWeb",
    icon: Codicon.remote,
    content: {
      type: "startEntry",
      command: "command:workbench.action.remote.showMenu"
    }
  },
  {
    id: "topLevelOpenTunnel",
    title: localize("gettingStarted.topLevelOpenTunnel.title", "Open Tunnel..."),
    description: localize("gettingStarted.topLevelOpenTunnel.description", "Connect to a remote machine through a Tunnel"),
    when: "isWeb && showRemoteStartEntryInWeb",
    icon: Codicon.remote,
    content: {
      type: "startEntry",
      command: "command:workbench.action.remote.showWebStartEntryActions"
    }
  }
];
const Button = (title, href) => `[${title}](${href})`;
const CopilotStepTitle = localize("gettingStarted.copilotSetup.title", "Use AI features with Copilot for free");
const CopilotDescription = localize({ key: "gettingStarted.copilotSetup.description", comment: ['{Locked="["}', '{Locked="]({0})"}'] }, "You can use [Copilot]({0}) to generate code across multiple files, fix errors, ask questions about your code, and much more using natural language.", defaultChat.documentationUrl ?? "");
const CopilotTermsString = localize({ key: "gettingStarted.copilotSetup.terms", comment: ['{Locked="]({2})"}', '{Locked="]({3})"}'] }, "By continuing with {0} Copilot, you agree to {1}'s [Terms]({2}) and [Privacy Statement]({3})", defaultChat.provider.default.name, defaultChat.provider.default.name, defaultChat.termsStatementUrl, defaultChat.privacyStatementUrl);
const CopilotAnonymousButton = Button(localize("setupCopilotButton.setup", "Use AI Features"), `command:workbench.action.chat.triggerSetupAnonymousWithoutDialog`);
const CopilotSignedOutButton = Button(localize("setupCopilotButton.setup", "Use AI Features"), `command:workbench.action.chat.triggerSetup`);
const CopilotSignedInButton = Button(localize("setupCopilotButton.setup", "Use AI Features"), `command:workbench.action.chat.triggerSetup`);
const CopilotCompleteButton = Button(localize("setupCopilotButton.chatWithCopilot", "Start to Chat"), "command:workbench.action.chat.open");
function createCopilotSetupStep(id, button, when, includeTerms) {
  const description = includeTerms ? `${CopilotDescription}
${CopilotTermsString}
${button}` : `${CopilotDescription}
${button}`;
  return {
    id,
    title: CopilotStepTitle,
    description,
    when: `${when} && !chatSetupHidden && !chatSetupDisabledInWorkspace`,
    media: {
      type: "svg",
      altText: "VS Code Copilot multi file edits",
      path: "multi-file-edits.svg"
    }
  };
}
const walkthroughs = [
  {
    id: "Setup",
    title: localize("gettingStarted.setup.title", "Get started with VS Code"),
    description: localize("gettingStarted.setup.description", "Customize your editor, learn the basics, and start coding"),
    isFeatured: true,
    icon: setupIcon,
    when: "!isWeb",
    walkthroughPageTitle: localize("gettingStarted.setup.walkthroughPageTitle", "Setup VS Code"),
    next: "Beginner",
    content: {
      type: "steps",
      steps: [
        createCopilotSetupStep("CopilotSetupAnonymous", CopilotAnonymousButton, "chatAnonymous && !chatSetupCompleted", true),
        createCopilotSetupStep("CopilotSetupSignedOut", CopilotSignedOutButton, "chatEntitlementSignedOut && !chatAnonymous && !github.copilot.hasByokModels", false),
        createCopilotSetupStep("CopilotSetupComplete", CopilotCompleteButton, "chatSetupCompleted && !chatSetupDisabled && (chatAnonymous || chatPlanPro || chatPlanProPlus || chatPlanMax || chatPlanBusiness || chatPlanEnterprise || chatPlanFree)", false),
        createCopilotSetupStep("CopilotSetupSignedIn", CopilotSignedInButton, "!chatEntitlementSignedOut && (!chatSetupCompleted || chatSetupDisabled || chatPlanCanSignUp)", false),
        {
          id: "pickColorTheme",
          title: localize("gettingStarted.pickColor.title", "Choose your theme"),
          description: localize("gettingStarted.pickColor.description.interpolated", "The right theme helps you focus on your code, is easy on your eyes, and is simply more fun to use.\n{0}", Button(localize("titleID", "Browse Color Themes"), "command:workbench.action.selectTheme")),
          completionEvents: [
            "onSettingChanged:workbench.colorTheme",
            "onCommand:workbench.action.selectTheme"
          ],
          media: { type: "markdown", path: "theme_picker" }
        },
        {
          id: "videoTutorial",
          title: localize("gettingStarted.videoTutorial.title", "Watch video tutorials"),
          description: localize("gettingStarted.videoTutorial.description.interpolated", "Watch the first in a series of short & practical video tutorials for VS Code's key features.\n{0}", Button(localize("watch", "Watch Tutorial"), "https://aka.ms/vscode-getting-started-video")),
          media: { type: "svg", altText: "VS Code Settings", path: "learn.svg" }
        }
      ]
    }
  },
  {
    id: "SetupWeb",
    title: localize("gettingStarted.setupWeb.title", "Get started with VS Code"),
    description: localize("gettingStarted.setupWeb.description", "Customize your editor, learn the basics, and start coding"),
    isFeatured: true,
    icon: setupIcon,
    when: "isWeb",
    next: "Beginner",
    walkthroughPageTitle: localize("gettingStarted.setupWeb.walkthroughPageTitle", "Setup VS Code"),
    content: {
      type: "steps",
      steps: [
        {
          id: "pickColorThemeWeb",
          title: localize("gettingStarted.pickColor.title", "Choose your theme"),
          description: localize("gettingStarted.pickColor.description.interpolated", "The right theme helps you focus on your code, is easy on your eyes, and is simply more fun to use.\n{0}", Button(localize("titleID", "Browse Color Themes"), "command:workbench.action.selectTheme")),
          completionEvents: [
            "onSettingChanged:workbench.colorTheme",
            "onCommand:workbench.action.selectTheme"
          ],
          media: { type: "markdown", path: "theme_picker" }
        },
        {
          id: "menuBarWeb",
          title: localize("gettingStarted.menuBar.title", "Just the right amount of UI"),
          description: localize("gettingStarted.menuBar.description.interpolated", "The full menu bar is available in the dropdown menu to make room for your code. Toggle its appearance for faster access. \n{0}", Button(localize("toggleMenuBar", "Toggle Menu Bar"), "command:workbench.action.toggleMenuBar")),
          when: "isWeb",
          media: {
            type: "svg",
            altText: "Comparing menu dropdown with the visible menu bar.",
            path: "menuBar.svg"
          }
        },
        {
          id: "extensionsWebWeb",
          title: localize("gettingStarted.extensions.title", "Code with extensions"),
          description: localize("gettingStarted.extensionsWeb.description.interpolated", "Extensions are VS Code's power-ups. A growing number are becoming available in the web.\n{0}", Button(localize("browsePopularWeb", "Browse Popular Web Extensions"), "command:workbench.extensions.action.showPopularExtensions")),
          when: "workspacePlatform == 'webworker'",
          media: {
            type: "svg",
            altText: "VS Code extension marketplace with featured language extensions",
            path: "extensions-web.svg"
          }
        },
        {
          id: "findLanguageExtensionsWeb",
          title: localize("gettingStarted.findLanguageExts.title", "Rich support for all your languages"),
          description: localize("gettingStarted.findLanguageExts.description.interpolated", "Code smarter with syntax highlighting, inline suggestions, linting and debugging. While many languages are built-in, many more can be added as extensions.\n{0}", Button(localize("browseLangExts", "Browse Language Extensions"), "command:workbench.extensions.action.showLanguageExtensions")),
          when: "workspacePlatform != 'webworker'",
          media: {
            type: "svg",
            altText: "Language extensions",
            path: "languages.svg"
          }
        },
        {
          id: "settingsSyncWeb",
          title: localize("gettingStarted.settingsSync.title", "Sync settings across devices"),
          description: localize("gettingStarted.settingsSync.description.interpolated", "Keep your essential customizations backed up and updated across all your devices.\n{0}", Button(localize("enableSync", "Backup and Sync Settings"), "command:workbench.userDataSync.actions.turnOn")),
          when: "syncStatus != uninitialized",
          completionEvents: ["onEvent:sync-enabled"],
          media: {
            type: "svg",
            altText: 'The "Turn on Sync" entry in the settings gear menu.',
            path: "settingsSync.svg"
          }
        },
        {
          id: "commandPaletteTaskWeb",
          title: localize("gettingStarted.commandPalette.title", "Unlock productivity with the Command Palette "),
          description: localize("gettingStarted.commandPalette.description.interpolated", "Run commands without reaching for your mouse to accomplish any task in VS Code.\n{0}", Button(localize("commandPalette", "Open Command Palette"), "command:workbench.action.showCommands")),
          media: { type: "svg", altText: "Command Palette overlay for searching and executing commands.", path: "commandPalette.svg" }
        },
        {
          id: "pickAFolderTask-WebWeb",
          title: localize("gettingStarted.setup.OpenFolder.title", "Open up your code"),
          description: localize("gettingStarted.setup.OpenFolderWeb.description.interpolated", "You're all set to start coding. You can open a local project or a remote repository to get your files into VS Code.\n{0}\n{1}", Button(localize("openFolder", "Open Folder"), "command:workbench.action.addRootFolder"), Button(localize("openRepository", "Open Repository"), "command:remoteHub.openRepository")),
          when: "workspaceFolderCount == 0",
          media: {
            type: "svg",
            altText: "Explorer view showing buttons for opening folder and cloning repository.",
            path: "openFolder.svg"
          }
        },
        {
          id: "quickOpenWeb",
          title: localize("gettingStarted.quickOpen.title", "Quickly navigate between your files"),
          description: localize("gettingStarted.quickOpen.description.interpolated", "Navigate between files in an instant with one keystroke. Tip: Open multiple files by pressing the right arrow key.\n{0}", Button(localize("quickOpen", "Quick Open a File"), "command:toSide:workbench.action.quickOpen")),
          when: "workspaceFolderCount != 0",
          media: {
            type: "svg",
            altText: "Go to file in quick search.",
            path: "search.svg"
          }
        }
      ]
    }
  },
  {
    id: "SetupAccessibility",
    title: localize("gettingStarted.setupAccessibility.title", "Get Started with Accessibility Features"),
    description: localize("gettingStarted.setupAccessibility.description", "Learn the tools and shortcuts that make VS Code accessible. Note that some actions are not actionable from within the context of the walkthrough."),
    isFeatured: true,
    icon: setupIcon,
    when: CONTEXT_ACCESSIBILITY_MODE_ENABLED.key,
    next: "Setup",
    walkthroughPageTitle: localize("gettingStarted.setupAccessibility.walkthroughPageTitle", "Setup VS Code Accessibility"),
    content: {
      type: "steps",
      steps: [
        {
          id: "accessibilityHelp",
          title: localize("gettingStarted.accessibilityHelp.title", "Use the accessibility help dialog to learn about features"),
          description: localize("gettingStarted.accessibilityHelp.description.interpolated", "The accessibility help dialog provides information about what to expect from a feature and the commands/keybindings to operate them.\n With focus in an editor, terminal, notebook, chat response, comment, or debug console, the relevant dialog can be opened with the Open Accessibility Help command.\n{0}", Button(localize("openAccessibilityHelp", "Open Accessibility Help"), "command:editor.action.accessibilityHelp")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "accessibleView",
          title: localize("gettingStarted.accessibleView.title", "Screen reader users can inspect content line by line, character by character in the accessible view."),
          description: localize("gettingStarted.accessibleView.description.interpolated", "The accessible view is available for the terminal, hovers, notifications, comments, notebook output, chat responses, inline completions, and debug console output.\n With focus in any of those features, it can be opened with the Open Accessible View command.\n{0}", Button(localize("openAccessibleView", "Open Accessible View"), "command:editor.action.accessibleView")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "verbositySettings",
          title: localize("gettingStarted.verbositySettings.title", "Control the verbosity of aria labels"),
          description: localize("gettingStarted.verbositySettings.description.interpolated", "Screen reader verbosity settings exist for features around the workbench so that once a user is familiar with a feature, they can avoid hearing hints about how to operate it. For example, features for which an accessibility help dialog exists will indicate how to open the dialog until the verbosity setting for that feature has been disabled.\n These and other accessibility settings can be configured by running the Open Accessibility Settings command.\n{0}", Button(localize("openVerbositySettings", "Open Accessibility Settings"), "command:workbench.action.openAccessibilitySettings")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "commandPaletteTaskAccessibility",
          title: localize("gettingStarted.commandPaletteAccessibility.title", "Unlock productivity with the Command Palette "),
          description: localize("gettingStarted.commandPaletteAccessibility.description.interpolated", "Run commands without reaching for your mouse to accomplish any task in VS Code.\n{0}", Button(localize("commandPalette", "Open Command Palette"), "command:workbench.action.showCommands")),
          media: { type: "markdown", path: "empty" }
        },
        {
          id: "keybindingsAccessibility",
          title: localize("gettingStarted.keyboardShortcuts.title", "Customize your keyboard shortcuts"),
          description: localize("gettingStarted.keyboardShortcuts.description.interpolated", "Once you have discovered your favorite commands, create custom keyboard shortcuts for instant access.\n{0}", Button(localize("keyboardShortcuts", "Keyboard Shortcuts"), "command:toSide:workbench.action.openGlobalKeybindings")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "accessibilitySignals",
          title: localize("gettingStarted.accessibilitySignals.title", "Fine tune which accessibility signals you want to receive via audio or a braille device"),
          description: localize("gettingStarted.accessibilitySignals.description.interpolated", "Accessibility sounds and announcements are played around the workbench for different events.\n These can be discovered and configured using the List Signal Sounds and List Signal Announcements commands.\n{0}\n{1}", Button(localize("listSignalSounds", "List Signal Sounds"), "command:signals.sounds.help"), Button(localize("listSignalAnnouncements", "List Signal Announcements"), "command:accessibility.announcement.help")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "hover",
          title: localize("gettingStarted.hover.title", "Access the hover in the editor to get more information on a variable or symbol"),
          description: localize("gettingStarted.hover.description.interpolated", "While focus is in the editor on a variable or symbol, a hover can be focused with the Show or Open Hover command.\n{0}", Button(localize("showOrFocusHover", "Show or Focus Hover"), "command:editor.action.showHover")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "goToSymbol",
          title: localize("gettingStarted.goToSymbol.title", "Navigate to symbols in a file"),
          description: localize("gettingStarted.goToSymbol.description.interpolated", "The Go to Symbol command is useful for navigating between important landmarks in a document.\n{0}", Button(localize("openGoToSymbol", "Go to Symbol"), "command:editor.action.goToSymbol")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "codeFolding",
          title: localize("gettingStarted.codeFolding.title", "Use code folding to collapse blocks of code and focus on the code you're interested in."),
          description: localize("gettingStarted.codeFolding.description.interpolated", "Fold or unfold a code section with the Toggle Fold command.\n{0}\n Fold or unfold recursively with the Toggle Fold Recursively Command\n{1}\n", Button(localize("toggleFold", "Toggle Fold"), "command:editor.toggleFold"), Button(localize("toggleFoldRecursively", "Toggle Fold Recursively"), "command:editor.toggleFoldRecursively")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "intellisense",
          title: localize("gettingStarted.intellisense.title", "Use Intellisense to improve coding efficiency"),
          description: localize("gettingStarted.intellisense.description.interpolated", "Intellisense suggestions can be opened with the Trigger Intellisense command.\n{0}\n Inline intellisense suggestions can be triggered with Trigger Inline Suggestion\n{1}\n Useful settings include editor.inlineCompletionsAccessibilityVerbose and editor.screenReaderAnnounceInlineSuggestion.", Button(localize("triggerIntellisense", "Trigger Intellisense"), "command:editor.action.triggerSuggest"), Button(localize("triggerInlineSuggestion", "Trigger Inline Suggestion"), "command:editor.action.inlineSuggest.trigger")),
          media: {
            type: "markdown",
            path: "empty"
          }
        },
        {
          id: "accessibilitySettings",
          title: localize("gettingStarted.accessibilitySettings.title", "Configure accessibility settings"),
          description: localize("gettingStarted.accessibilitySettings.description.interpolated", "Accessibility settings can be configured by running the Open Accessibility Settings command.\n{0}", Button(localize("openAccessibilitySettings", "Open Accessibility Settings"), "command:workbench.action.openAccessibilitySettings")),
          media: { type: "markdown", path: "empty" }
        },
        {
          id: "dictation",
          title: localize("gettingStarted.dictation.title", "Use dictation to write code and text in the editor and terminal"),
          description: localize("gettingStarted.dictation.description.interpolated", "Dictation allows you to write code and text using your voice. It can be activated with the Voice: Start Dictation in Editor command.\n{0}\n For dictation in the terminal, use the Voice: Start Dictation in Terminal and Voice: Stop Dictation in Terminal commands.\n{1}\n{2}", Button(localize("toggleDictation", "Voice: Start Dictation in Editor"), "command:workbench.action.editorDictation.start"), Button(localize("terminalStartDictation", "Terminal: Start Dictation in Terminal"), "command:workbench.action.terminal.startVoice"), Button(localize("terminalStopDictation", "Terminal: Stop Dictation in Terminal"), "command:workbench.action.terminal.stopVoice")),
          when: "hasSpeechProvider",
          media: { type: "markdown", path: "empty" }
        }
      ]
    }
  },
  {
    id: "Beginner",
    isFeatured: false,
    title: localize("gettingStarted.beginner.title", "Learn the Fundamentals"),
    icon: beginnerIcon,
    description: localize("gettingStarted.beginner.description", "Get an overview of the most essential features"),
    walkthroughPageTitle: localize("gettingStarted.beginner.walkthroughPageTitle", "Essential Features"),
    content: {
      type: "steps",
      steps: [
        {
          id: "settingsAndSync",
          title: localize("gettingStarted.settings.title", "Tune your settings"),
          description: localize("gettingStarted.settingsAndSync.description.interpolated", "Customize every aspect of VS Code and [sync](command:workbench.userDataSync.actions.turnOn) customizations across devices.\n{0}", Button(localize("tweakSettings", "Open Settings"), "command:toSide:workbench.action.openSettings")),
          when: "workspacePlatform != 'webworker' && syncStatus != uninitialized",
          completionEvents: ["onEvent:sync-enabled"],
          media: {
            type: "svg",
            altText: "VS Code Settings",
            path: "settings.svg"
          }
        },
        {
          id: "extensions",
          title: localize("gettingStarted.extensions.title", "Code with extensions"),
          description: localize("gettingStarted.extensions.description.interpolated", "Extensions are VS Code's power-ups. They range from handy productivity hacks, expanding out-of-the-box features, to adding completely new capabilities.\n{0}", Button(localize("browsePopular", "Browse Popular Extensions"), "command:workbench.extensions.action.showPopularExtensions")),
          when: "workspacePlatform != 'webworker'",
          media: {
            type: "svg",
            altText: "VS Code extension marketplace with featured language extensions",
            path: "extensions.svg"
          }
        },
        {
          id: "terminal",
          title: localize("gettingStarted.terminal.title", "Built-in terminal"),
          description: localize("gettingStarted.terminal.description.interpolated", "Quickly run shell commands and monitor build output, right next to your code.\n{0}", Button(localize("showTerminal", "Open Terminal"), "command:workbench.action.terminal.toggleTerminal")),
          when: "workspacePlatform != 'webworker' && remoteName != codespaces && !terminalIsOpen",
          media: {
            type: "svg",
            altText: "Integrated terminal running a few npm commands",
            path: "terminal.svg"
          }
        },
        {
          id: "debugging",
          title: localize("gettingStarted.debug.title", "Watch your code in action"),
          description: localize("gettingStarted.debug.description.interpolated", "Accelerate your edit, build, test, and debug loop by setting up a launch configuration.\n{0}", Button(localize("runProject", "Run your Project"), "command:workbench.action.debug.selectandstart")),
          when: "workspacePlatform != 'webworker' && workspaceFolderCount != 0",
          media: {
            type: "svg",
            altText: "Run and debug view.",
            path: "debug.svg"
          }
        },
        {
          id: "scmClone",
          title: localize("gettingStarted.scm.title", "Track your code with Git"),
          description: localize("gettingStarted.scmClone.description.interpolated", "Set up the built-in version control for your project to track your changes and collaborate with others.\n{0}", Button(localize("cloneRepo", "Clone Repository"), "command:git.clone")),
          when: "config.git.enabled && !git.missing && workspaceFolderCount == 0",
          media: {
            type: "svg",
            altText: "Source Control view.",
            path: "git.svg"
          }
        },
        {
          id: "scmSetup",
          title: localize("gettingStarted.scm.title", "Track your code with Git"),
          description: localize("gettingStarted.scmSetup.description.interpolated", "Set up the built-in version control for your project to track your changes and collaborate with others.\n{0}", Button(localize("initRepo", "Initialize Git Repository"), "command:git.init")),
          when: "config.git.enabled && !git.missing && workspaceFolderCount != 0 && gitOpenRepositoryCount == 0",
          media: {
            type: "svg",
            altText: "Source Control view.",
            path: "git.svg"
          }
        },
        {
          id: "scm",
          title: localize("gettingStarted.scm.title", "Track your code with Git"),
          description: localize("gettingStarted.scm.description.interpolated", "No more looking up Git commands! Git and GitHub workflows are seamlessly integrated.\n{0}", Button(localize("openSCM", "Open Source Control"), "command:workbench.view.scm")),
          when: "config.git.enabled && !git.missing && workspaceFolderCount != 0 && gitOpenRepositoryCount != 0 && activeViewlet != 'workbench.view.scm'",
          media: {
            type: "svg",
            altText: "Source Control view.",
            path: "git.svg"
          }
        },
        {
          id: "installGit",
          title: localize("gettingStarted.installGit.title", "Install Git"),
          description: localize({ key: "gettingStarted.installGit.description.interpolated", comment: ["The placeholders are command link items should not be translated"] }, "Install Git to track changes in your projects.\n{0}\n{1}Reload window{2} after installation to complete Git setup.", Button(localize("installGit", "Install Git"), "https://aka.ms/vscode-install-git"), "[", "](command:workbench.action.reloadWindow)"),
          when: "git.missing",
          media: {
            type: "svg",
            altText: "Install Git.",
            path: "git.svg"
          },
          completionEvents: [
            "onContext:git.state == initialized"
          ]
        },
        {
          id: "tasks",
          title: localize("gettingStarted.tasks.title", "Automate your project tasks"),
          when: "workspaceFolderCount != 0 && workspacePlatform != 'webworker'",
          description: localize("gettingStarted.tasks.description.interpolated", "Create tasks for your common workflows and enjoy the integrated experience of running scripts and automatically checking results.\n{0}", Button(localize("runTasks", "Run Auto-detected Tasks"), "command:workbench.action.tasks.runTask")),
          media: {
            type: "svg",
            altText: "Task runner.",
            path: "runTask.svg"
          }
        },
        {
          id: "shortcuts",
          title: localize("gettingStarted.shortcuts.title", "Customize your shortcuts"),
          description: localize("gettingStarted.shortcuts.description.interpolated", "Once you have discovered your favorite commands, create custom keyboard shortcuts for instant access.\n{0}", Button(localize("keyboardShortcuts", "Keyboard Shortcuts"), "command:toSide:workbench.action.openGlobalKeybindings")),
          media: {
            type: "svg",
            altText: "Interactive shortcuts.",
            path: "shortcuts.svg"
          }
        },
        {
          id: "workspaceTrust",
          title: localize("gettingStarted.workspaceTrust.title", "Safely browse and edit code"),
          description: localize("gettingStarted.workspaceTrust.description.interpolated", "{0} lets you decide whether your project folders should **allow or restrict** automatic code execution __(required for extensions, debugging, etc)__.\nOpening a file/folder will prompt to grant trust. You can always {1} later.", Button(localize("workspaceTrust", "Workspace Trust"), "https://code.visualstudio.com/docs/editor/workspace-trust"), Button(localize("enableTrust", "enable trust"), "command:toSide:workbench.trust.manage")),
          when: "workspacePlatform != 'webworker' && !isWorkspaceTrusted && workspaceFolderCount == 0",
          media: {
            type: "svg",
            altText: "Workspace Trust editor in Restricted mode and a primary button for switching to Trusted mode.",
            path: "workspaceTrust.svg"
          }
        }
      ]
    }
  },
  {
    id: "notebooks",
    title: localize("gettingStarted.notebook.title", "Customize Notebooks"),
    description: "",
    icon: setupIcon,
    isFeatured: false,
    when: `config.${NotebookSetting.openGettingStarted} && userHasOpenedNotebook`,
    walkthroughPageTitle: localize("gettingStarted.notebook.walkthroughPageTitle", "Notebooks"),
    content: {
      type: "steps",
      steps: [
        {
          completionEvents: ["onCommand:notebook.setProfile"],
          id: "notebookProfile",
          title: localize("gettingStarted.notebookProfile.title", "Select the layout for your notebooks"),
          description: localize("gettingStarted.notebookProfile.description", "Get notebooks to feel just the way you prefer"),
          when: "userHasOpenedNotebook",
          media: {
            type: "markdown",
            path: "notebookProfile"
          }
        }
      ]
    }
  }
];
export {
  copilotSettingsMessage,
  gettingStartedContentRegistry,
  moduleToContent,
  startEntries,
  walkthroughs
};
//# sourceMappingURL=data:application/json;base64,ewogICJ2ZXJzaW9uIjogMywKICAic291cmNlcyI6IFsiQzpcXHZzY29kZS0xLjE1MC4wXFxzcmNcXHZzXFx3b3JrYmVuY2hcXGNvbnRyaWJcXHdlbGNvbWVHZXR0aW5nU3RhcnRlZFxcY29tbW9uXFxnZXR0aW5nU3RhcnRlZENvbnRlbnQudHMiXSwKICAibWFwcGluZ3MiOiAiQUFLQSxPQUFPLHdCQUF3QjtBQUMvQixPQUFPLDZCQUE2QjtBQUNwQyxPQUFPLDRCQUE0QjtBQUNuQyxTQUFTLGdCQUFnQjtBQUN6QixTQUFTLGVBQWU7QUFFeEIsU0FBUyxvQkFBb0I7QUFDN0IsU0FBUyx1QkFBdUI7QUFDaEMsU0FBUywwQ0FBMEM7QUFFbkQsT0FBTyxhQUFhO0FBTXBCLE1BQU0sY0FBYztBQUFBLEVBQ25CLGtCQUFrQixRQUFRLGtCQUFrQixvQkFBb0I7QUFBQSxFQUNoRSxVQUFVLFFBQVEsa0JBQWtCLFlBQVksRUFBRSxTQUFTLEVBQUUsTUFBTSxHQUFHLEVBQUU7QUFBQSxFQUN4RSxzQkFBc0IsUUFBUSxrQkFBa0Isd0JBQXdCO0FBQUEsRUFDeEUsbUJBQW1CLFFBQVEsa0JBQWtCLHFCQUFxQjtBQUFBLEVBQ2xFLHFCQUFxQixRQUFRLGtCQUFrQix1QkFBdUI7QUFDdkU7QUFFTyxTQUFTLHVCQUF1QixtQkFBbUM7QUFDekUsU0FBTyxTQUFTLEVBQUUsS0FBSyxZQUFZLFNBQVMsQ0FBQyxnQkFBZ0IscUJBQXFCLG1CQUFtQixFQUFFLEdBQUcsK0lBQStJLFlBQVksU0FBUyxRQUFRLE1BQU0sWUFBWSxzQkFBc0IsaUJBQWlCO0FBQ2hWO0FBRUEsTUFBTSxzQ0FBc0M7QUFBQSxFQUE1QztBQUVDLFNBQWlCLFlBQVksb0JBQUksSUFBNEM7QUFBQTtBQUFBLEVBRTdFLGlCQUFpQixVQUFrQixVQUFnRDtBQUNsRixTQUFLLFVBQVUsSUFBSSxVQUFVLFFBQVE7QUFBQSxFQUN0QztBQUFBLEVBRUEsWUFBWSxVQUE4RDtBQUN6RSxXQUFPLEtBQUssVUFBVSxJQUFJLFFBQVE7QUFBQSxFQUNuQztBQUNEO0FBQ08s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
