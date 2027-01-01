cask "usta" do
  version "0.14.0,42"
  sha256 "b941bd5840354afe1fb99841bfd7da0a554235dd9237f0ea97759c5321dcd0f5"

  url "https://github.com/XXX1694/usta/releases/download/v#{version.csv.first}-beta.#{version.csv.second}/Usta.dmg"
  name "Usta"
  desc "Agentic development environment around the Claude Code CLI"
  homepage "https://github.com/XXX1694/usta"

  livecheck do
    url :url
    regex(/^v?(\d+(?:\.\d+)+)-beta\.(\d+)$/i)
    strategy :github_latest do |json, regex|
      match = json["tag_name"]&.match(regex)
      next if match.blank?

      "#{match[1]},#{match[2]}"
    end
  end

  auto_updates true
  depends_on arch: :arm64
  depends_on macos: :ventura

  app "Usta.app"

  uninstall quit:   "dev.usta.app",
            delete: "#{appdir}/.Usta.app.update"

  zap trash: [
    "~/Library/Application Support/Usta",
    "~/Library/Logs/Usta",
    "~/Library/Preferences/dev.usta.app.plist",
  ]

  caveats <<~EOS
    Usta updates itself, so `brew upgrade` leaves it alone.

    Neither `brew uninstall` nor `--zap` touches the working copies of agents
    in ~/.ade/worktrees or Usta's lines in the .claude/settings.local.json of
    your projects. The lines do nothing without Usta. To take them out, use
    Settings > Projects > Remove... in Usta before you uninstall it.
  EOS
end
