#!/usr/bin/env bash
# Integrate all 30 open PRs into one local branch for testing.
#
# All PRs branch from a common ancestor with main (382eff5) and share
# egui-0.37 upgrade commits not yet in main.  We start from
# refs/remotes/pr/41 (the shared feat base) and cherry-pick the unique
# commits from every other PR.
#
# Several fix/* commits also appear inside feat/* branches (the contributor
# built feat branches on top of the fixes).  We collect all commits to
# apply, deduplicate by SHA, and apply each once.
#
# Usage: scripts/integrate_prs.sh [--reset]
#   --reset  delete and recreate the integration branch from scratch.
set -euo pipefail

BRANCH="integration/test-all-prs"
READ_TOKEN="${GITHUB_READ_TOKEN:-}"
REPO="nikescar/egui-material3"

ORDER=(30 31 32 33 34 35 36 37 38 39 42 43 44 45 46 47 48 49 50 52 53 57 58 59 51 54 55 56)
declare -A PARENT
for pr in 30 31 32 33 34 35 36 37 38 39 42 43 44 45 46 47 48 49 50 52 53 57 58 59; do
  PARENT[$pr]="refs/remotes/pr/41"
done
PARENT[51]="refs/remotes/pr/45"
PARENT[54]="refs/remotes/pr/45"
PARENT[55]="refs/remotes/pr/45"
PARENT[56]="refs/remotes/pr/45"

log()  { echo "[integrate] $*"; }
die()  { echo "[integrate] ERROR: $*" >&2; exit 1; }
warn() { echo "[integrate] WARN: $*"; }

fetch_prs() {
  local url
  if [[ -n "$READ_TOKEN" ]]; then
    url="https://${READ_TOKEN}@github.com/${REPO}.git"
  else
    url="https://github.com/${REPO}.git"
  fi
  log "Fetching PR refs ..."
  git fetch "$url" 'refs/pull/*/head:refs/remotes/pr/*' --quiet
  log "Fetch done."
}

setup_branch() {
  local base="refs/remotes/pr/41"
  if git show-ref --verify --quiet "refs/heads/$BRANCH"; then
    if [[ "${1:-}" == "--reset" ]]; then
      # Detach onto the base ref so we can delete $BRANCH even if we're on it.
      # Do NOT checkout main: the script lives only on this branch.
      git checkout --detach --quiet "$base"
      log "Deleting existing $BRANCH"
      git branch -D "$BRANCH"
    else
      die "Branch '$BRANCH' exists. Run with --reset to recreate."
    fi
  fi
  git checkout -b "$BRANCH" "$base"
  log "Created $BRANCH from $base  ($(git log --oneline "$base" ^main | wc -l | tr -d ' ') commits above main)"
}

collect_commits() {
  declare -A seen
  for pr in "${ORDER[@]}"; do
    local ref="refs/remotes/pr/$pr"
    local parent="${PARENT[$pr]}"
    if ! git rev-parse --verify "$ref" >/dev/null 2>&1; then
      continue
    fi
    while IFS= read -r sha; do
      if [[ -z "${seen[$sha]+x}" ]]; then
        seen[$sha]="$pr"
        echo "$sha $pr"
      fi
    done < <(git log --reverse --format="%H" "$ref" ^"$parent")
  done
}

cherry_pick_all() {
  local applied=0 skipped=0 conflicted=0
  while IFS=' ' read -r sha pr; do
    local msg; msg=$(git log -1 --format="%s" "$sha")
    if git cherry-pick "$sha" 2>/dev/null; then
      (( applied++ )) || true
    else
      local nconflict; nconflict=$(git status --porcelain | grep -c "^UU\|^AA\|^DD\|^AU\|^UA\|^DU\|^UD" || true)
      if [[ "$nconflict" -eq 0 && -z "$(git status --porcelain)" ]]; then
        git cherry-pick --skip 2>/dev/null || true
        (( skipped++ )) || true
        warn "skip (already applied): $sha [$msg]"
        continue
      fi
      git diff --name-only --diff-filter=U | xargs -r git checkout --theirs --
      git add -A
      git -c core.editor=true cherry-pick --continue 2>/dev/null || \
        git commit -m "$msg  [conflict: used PR#$pr version]" --allow-empty
      (( conflicted++ )) || true
      warn "conflict resolved (PR#$pr theirs): $sha [$msg]"
    fi
  done < <(collect_commits)
  log "Applied: $applied  Skipped (dup): $skipped  Conflicts resolved: $conflicted"
}

fix_lib_rs() {
  local lib="src/lib.rs"
  local changed=0
  add_mod() {
    local mod="$1" after="$2"
    if ! grep -q "^pub mod ${mod};" "$lib" && grep -q "^pub mod ${after};" "$lib"; then
      sed -i "s|^pub mod ${after};|pub mod ${after};\npub mod ${mod};|" "$lib"
      (( changed++ )) || true
      log "  added mod: $mod"
    fi
  }
  add_mod bottom_sheet      bottom_app_bar
  add_mod button_group      button
  add_mod carousel          card2    # ensure carousel present
  add_mod color             carousel
  add_mod date_picker       datatable
  add_mod divider           dialog
  add_mod fab_menu          fab
  add_mod loading_indicator list
  add_mod navigation        menu
  add_mod navigation_bar    navigation
  add_mod navigation_rail   navigation_bar
  add_mod scrim             radio
  add_mod search            scrim
  add_mod segmented_button  search
  add_mod shapes            select
  add_mod side_sheet        select
  add_mod split_button      snackbar
  add_mod time_picker       timeline

  # Replace the full pub use block with the canonical version that includes
  # all types from every PR, using Python for reliable multiline replacement.
  if ! grep -q "button_group::{ButtonGroup" "$lib"; then
    python3 - "$lib" <<'PYEOF'
import re, sys
path = sys.argv[1]
txt = open(path).read()
block = r'''pub use {
    actionsheet::{action_sheet, ActionButton, ActionGroup, MaterialActionSheet},
    badge::{badge, badge_dot, BadgeColor, BadgePosition, BadgeSize, MaterialBadge},
    bottom_app_bar::{bottom_app_bar, MaterialBottomAppBar, BOTTOM_APP_BAR_HEIGHT},
    bottom_sheet::{BottomSheet, BottomSheetKind, BottomSheetResponse, SheetCloseReason},
    breadcrumbs::{breadcrumbs, MaterialBreadcrumbs},
    button::{ButtonShape, ButtonSize, MaterialButton, MaterialButtonVariant},
    button_group::{ButtonGroup, ButtonGroupResponse},
    card2::{elevated_card2, filled_card2, outlined_card2, Card2Variant, MaterialCard2},
    carousel::{
        carousel, CarouselItem, CarouselItemLayout, CarouselMetrics, CarouselResponse,
        CarouselStrategy, MaterialCarousel,
    },
    checkbox::{checkbox, MaterialCheckbox},
    chips::{
        assist_chip, chip_set, filter_chip, input_chip, suggestion_chip, ChipResponse,
        ChipVariant, MaterialChip,
    },
    dashcounter::{dashcounter, CounterCard, MaterialDashCounter},
    datatable::{
        data_table, CellContent, ColumnWidth, DataTableCell, DataTableColumn, DataTableRow,
        DataTableSource, DataTableState, DataTableTheme, HAlign, MaterialDataTable, RowAction,
        SortDirection, VAlign,
    },
    dialog::{dialog, DialogCloseReason, DialogResponse, FullScreenDialog, MaterialDialog},
    divider::{divider, vertical_divider, DividerOrientation, MaterialDivider},
    drawer::{
        dismissible_drawer, modal_drawer, permanent_drawer, standard_drawer, DrawerAlignment,
        DrawerHeader, DrawerItem, DrawerSection, DrawerThemeData, DrawerVariant, MaterialDrawer,
    },
    egui::TextEdit, // Re-export egui's TextEdit
    fab::{
        fab_primary, fab_primary_container, fab_secondary, fab_secondary_container, fab_surface,
        fab_tertiary, fab_tertiary_container, ExtendedFabMetrics, FabMetrics, FabSize, FabVariant,
        MaterialFab,
    },
    fab_menu::{FabMenu, FabMenuColors, FabMenuResponse},
    floating_toolbar::{
        floating_toolbar, FloatingToolbarOrientation, FloatingToolbarStyle,
        MaterialFloatingToolbar, FLOATING_TOOLBAR_SIZE,
    },
    icon::{icon, paint_icon, Icon, MaterialIcon},
    iconbutton::{
        icon_button_filled, icon_button_filled_tonal, icon_button_outlined, icon_button_standard,
        icon_button_toggle, IconButtonColors, IconButtonMetrics, IconButtonShape, IconButtonSize,
        IconButtonVariant, IconButtonWidth, MaterialIconButton,
    },
    imagelist::{
        image_list, masonry_image_list, woven_image_list, ImageListItem, ImageListVariant,
        MaterialImageList,
    },
    input::{InputVariant, MaterialInput},
    layoutgrid::{debug_layout_grid, layout_grid, GridTile, GridTileBar, MaterialLayoutGrid},
    list::{
        list, list_item, ListItem, ListLeading, ListTileStyle, ListTileTitleAlignment, MaterialList,
        MaterialListState, VisualDensity,
    },
    loading_indicator::LoadingIndicator,
    material_theme::MaterialTheme,
    menu::{
        context_menu, menu, menu_item, Corner, FocusState, MaterialMenu, MenuBarThemeData,
        MenuButtonThemeData, MenuEntry, MenuItem, MenuStyle, MenuThemeData, MenuVariant,
        Positioning,
    },
    navigation::{NavigationBadge, NavigationItem},
    navigation_bar::{NavigationBar, NavigationBarVariant},
    navigation_rail::{NavigationRail, RailHeader},
    notification::{
        notification, MaterialNotification, MaterialNotificationWithOffset, NotificationAlign,
    },
    progress::{circular_progress, linear_progress, MaterialProgress, ProgressVariant},
    radio::{
        radio, radio_group, radio_list_tile, ListTileControlAffinity, MaterialRadio,
        MaterialRadioGroup, RadioListTile,
    },
    segmented_button::{Segment, SegmentedButton},
    select::{select, MaterialSelect, MenuAlignment, SelectVariant},
    side_sheet::{SideSheet, SideSheetKind, SideSheetResponse},
    slider::{
        range_slider, slider, MaterialRangeSlider, MaterialSlider, RangeValues, SliderInteraction,
        SliderSize, ThumbShape,
    },
    snackbar::{
        snackbar, snackbar_with_action, MaterialSnackbar, MaterialSnackbarWithOffset,
        SnackBarBehavior, SnackbarDuration, SnackbarHost, SnackbarId, SnackbarOutcome,
        SnackbarPosition, SnackbarResult, SnackbarVisuals,
    },
    split_button::{SplitButton, SplitButtonResponse},
    switch::{switch, MaterialSwitch},
    tabs::{tabs_primary, tabs_secondary, MaterialTabs, TabItem, TabLayout, TabVariant},
    theme::{
        get_global_color, get_global_color_role, get_global_theme, update_global_theme,
        ContrastLevel, MaterialThemeContext, MaterialThemeFile, ThemeMode,
    },
    timeline::{
        timeline, MaterialTimeline, TimelineDot, TimelineDotColor, TimelineDotVariant,
        TimelineItem, TimelinePosition,
    },
    tokens::{ColorRole, ColorScheme},
    toolbar::{
        docked_toolbar, scroll_area_id, scroll_area_offset, toolbar, MaterialToolbar,
        ToolbarElevation,
    },
    tooltip::{
        show_tooltip_on_hover, show_tooltip_on_hover_custom, tooltip, with_tooltip,
        MaterialTooltip, RichTooltip, RichTooltipResponse, TooltipPosition,
    },
    topappbar::{
        center_aligned_top_app_bar, large_flexible_top_app_bar, large_top_app_bar,
        medium_flexible_top_app_bar, medium_top_app_bar, top_app_bar, MaterialTopAppBar,
        TopAppBarScrollBehavior, TopAppBarVariant,
    },
    treeview::{tree_view, MaterialTreeView, TreeViewItem, TreeViewState},
};'''
out = re.sub(r'pub use \{.*?\};', block, txt, flags=re.DOTALL)
open(path, 'w').write(out)
print("replaced pub use block")
PYEOF
    (( changed++ )) || true
    log "  replaced pub use block with full canonical version"
  fi

  if [[ "$changed" -gt 0 ]]; then
    git add "$lib"
    git commit -m "fix(integration): add $changed missing pub mod/use declarations"
  fi
}

run_tests() {
  log "cargo check --features svg ..."
  # PR#59 makes resvg optional (svg feature) without adding cfg guards yet;
  # compile with --features svg until cfg guards land.
  cargo check --features svg 2>&1
  log "cargo test --features svg ..."
  cargo test --features svg 2>&1 || true
}

main() {
  cd "$(git rev-parse --show-toplevel)"
  fetch_prs
  setup_branch "${1:-}"
  log "Collecting and deduplicating commits across all PRs ..."
  cherry_pick_all
  log "Total commits above main: $(git log --oneline HEAD ^main | wc -l | tr -d ' ')"
  log "Re-adding missing pub mod/use declarations ..."
  fix_lib_rs
  log "Running tests ..."
  run_tests
  log "Done. Branch: $BRANCH"
}

main "$@"
