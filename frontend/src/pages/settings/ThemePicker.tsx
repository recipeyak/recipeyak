import * as stylex from "@stylexjs/stylex"
import { useState } from "react"

import { BetterLabel } from "@/components/Label"
import { RadioButton } from "@/components/RadioButton"
import { Select } from "@/components/Select"
import { useUserUpdate } from "@/queries/useUserUpdate"
import { themeSet } from "@/theme"
import { Theme, THEME_IDS, THEME_META, ThemeMode } from "@/themeConstants"
import { colors, fontSizes, lineHeights } from "@/tokens.stylex"
import { useUserTheme } from "@/useUserTheme"

const styles = stylex.create({
  themeCard: {
    display: "flex",
    maxWidth: "250px",
    cursor: "pointer",
    flexDirection: "column",
    alignItems: "flex-start",
    borderRadius: "0.375rem",
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: colors.border,
    backgroundColor: colors.backgroundCalendarDay,
  },
  themeOption: {
    display: "flex",
    width: "100%",
    alignItems: "center",
    gap: "0.25rem",
    borderTopWidth: "1px",
    borderRightWidth: 0,
    borderBottomWidth: 0,
    borderLeftWidth: 0,
    borderStyle: "solid",
    borderColor: colors.border,
    paddingBlock: "0.5rem",
    paddingInline: "0.75rem",
  },
  radioButton: {
    marginRight: "0.25rem",
  },
  optionName: {
    fontWeight: 500,
  },
  preview: {
    width: "100%",
    borderTopLeftRadius: "0.375rem",
    borderTopRightRadius: "0.375rem",
    borderBottomRightRadius: 0,
    borderBottomLeftRadius: 0,
  },
  root: {
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-start",
  },
  heading: {
    fontSize: fontSizes.xl,
    lineHeight: lineHeights.xl,
  },
  options: {
    display: "flex",
    flexDirection: "column",
    gap: "0.5rem",
  },
  mode: {
    display: "flex",
    flexDirection: "column",
  },
  singleTheme: {
    marginBlock: "0.5rem",
    display: "flex",
    flexWrap: "wrap",
    gap: "0.75rem",
  },
  syncedThemes: {
    display: "flex",
    columnGap: "1.25rem",
  },
  themeColumn: {
    display: "grid",
    gap: "0.5rem",
  },
})

function ThemeList(props: { value: Theme; onChange: (value: Theme) => void }) {
  return (
    <>
      {THEME_IDS.map((themeId) => {
        const theme = THEME_META[themeId]
        return (
          <label key={themeId} {...stylex.props(styles.themeCard)}>
            <RecipeDetailSkeleton fgFill={theme.fgFill} bgFill={theme.bgFill} />
            <div {...stylex.props(styles.themeOption)}>
              <RadioButton
                xstyle={styles.radioButton}
                checked={themeId === props.value}
                onClick={() => {
                  props.onChange(themeId)
                }}
              />
              <span {...stylex.props(styles.optionName)}>
                {theme.displayName}
              </span>
            </div>
          </label>
        )
      })}
    </>
  )
}

const RecipeDetailSkeleton = ({
  bgFill,
  fgFill,
}: {
  bgFill: string
  fgFill: string
}) => (
  <svg
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 270 168"
    // TODO: not sure this is doing anything
    preserveAspectRatio="slice xMidYMid"
    fill="none"
    {...stylex.props(styles.preview)}
  >
    <path fill={bgFill} d="M0 0h270v168H0z" />
    <path
      fill={fgFill}
      fillOpacity={0.5}
      d="M15 41.086a4.233 4.233 0 0 1 4.235-4.23h54.353a4.233 4.233 0 0 1 4.236 4.23v.705a4.233 4.233 0 0 1-4.236 4.23H19.235A4.233 4.233 0 0 1 15 41.792v-.705ZM15 55.187a4.233 4.233 0 0 1 4.235-4.23h87.53a4.233 4.233 0 0 1 4.235 4.23v.705a4.233 4.233 0 0 1-4.235 4.23h-87.53A4.233 4.233 0 0 1 15 55.892v-.705ZM15 69.993a4.233 4.233 0 0 1 4.235-4.23H75a4.233 4.233 0 0 1 4.235 4.23A4.233 4.233 0 0 1 75 74.223H19.235A4.233 4.233 0 0 1 15 69.993ZM127.941 113a3.527 3.527 0 0 1 3.53-3.525h42.353a3.527 3.527 0 0 1 3.529 3.525 3.527 3.527 0 0 1-3.529 3.525h-42.353a3.527 3.527 0 0 1-3.53-3.525ZM15 113a3.527 3.527 0 0 1 3.53-3.525h43.058c1.95 0 3.53 1.578 3.53 3.525a3.527 3.527 0 0 1-3.53 3.525H18.53A3.527 3.527 0 0 1 15 113ZM15 122.87c0-1.168.948-2.115 2.118-2.115h91.764a2.116 2.116 0 1 1 0 4.231H17.118A2.117 2.117 0 0 1 15 122.87ZM15 136.971c0-1.168.948-2.115 2.118-2.115H51c1.17 0 2.118.947 2.118 2.115A2.116 2.116 0 0 1 51 139.086H17.118A2.116 2.116 0 0 1 15 136.971ZM15 143.317c0-1.169.948-2.116 2.118-2.116h91.764a2.117 2.117 0 1 1 0 4.231H17.118A2.116 2.116 0 0 1 15 143.317ZM15 150.367c0-1.168.948-2.115 2.118-2.115h70.588c1.17 0 2.117.947 2.117 2.115a2.116 2.116 0 0 1-2.117 2.115H17.118A2.116 2.116 0 0 1 15 150.367ZM15 157.417c0-1.168.948-2.115 2.118-2.115h91.764c1.17 0 2.118.947 2.118 2.115a2.116 2.116 0 0 1-2.118 2.115H17.118A2.116 2.116 0 0 1 15 157.417ZM15 129.921c0-1.168.948-2.115 2.118-2.115h79.764c1.17 0 2.118.947 2.118 2.115a2.116 2.116 0 0 1-2.118 2.115H17.118A2.116 2.116 0 0 1 15 129.921ZM15 87.619c0-1.168.948-2.115 2.118-2.115h40.94c1.17 0 2.118.947 2.118 2.115a2.116 2.116 0 0 1-2.117 2.115H17.118A2.116 2.116 0 0 1 15 87.619ZM15 21.345c0-1.168.948-2.115 2.118-2.115h17.647c1.17 0 2.117.947 2.117 2.115a2.116 2.116 0 0 1-2.117 2.115H17.118A2.116 2.116 0 0 1 15 21.345ZM15 93.964c0-1.168.948-2.115 2.118-2.115h55.764c1.17 0 2.118.947 2.118 2.115a2.116 2.116 0 0 1-2.118 2.115H17.118A2.116 2.116 0 0 1 15 93.964ZM127.941 129.921c0-1.168.948-2.115 2.118-2.115h101.647c1.169 0 2.118.947 2.118 2.115a2.117 2.117 0 0 1-2.118 2.115H130.059a2.116 2.116 0 0 1-2.118-2.115ZM127.941 136.971c0-1.168.948-2.115 2.118-2.115h91.765a2.116 2.116 0 1 1 0 4.23h-91.765a2.116 2.116 0 0 1-2.118-2.115ZM127.941 122.87c0-1.168.948-2.115 2.118-2.115h91.765a2.116 2.116 0 1 1 0 4.231h-91.765a2.117 2.117 0 0 1-2.118-2.116ZM127.941 154.597c0-1.168.948-2.115 2.118-2.115H231.706c1.169 0 2.118.947 2.118 2.115a2.117 2.117 0 0 1-2.118 2.115H130.059a2.116 2.116 0 0 1-2.118-2.115ZM127.941 147.547c0-1.168.948-2.115 2.118-2.115h91.765a2.116 2.116 0 1 1 0 4.23h-91.765a2.116 2.116 0 0 1-2.118-2.115ZM127.941 19.23a4.233 4.233 0 0 1 4.235-4.23h118.589A4.233 4.233 0 0 1 255 19.23v80.374a4.233 4.233 0 0 1-4.235 4.231H132.176a4.233 4.233 0 0 1-4.235-4.23V19.23ZM127.941 161.647c0-1.168.948-2.115 2.118-2.115h91.765a2.116 2.116 0 1 1 0 4.231h-91.765a2.117 2.117 0 0 1-2.118-2.116Z"
    />
  </svg>
)

export function ThemePicker() {
  const updateUser = useUserUpdate()
  const theme = useUserTheme()

  const [formState, setFormState] = useState<{
    day: Theme
    night: Theme
    mode: ThemeMode
  }>(theme)

  const updateTheme = (args: { day: Theme; night: Theme; mode: ThemeMode }) => {
    setFormState(args)
    themeSet(args)
    updateUser.mutate(
      { theme_day: args.day, theme_night: args.night, theme_mode: args.mode },
      {
        onError: () => {
          setFormState(args)
          themeSet(args)
        },
      },
    )
  }

  return (
    <div {...stylex.props(styles.root)}>
      <BetterLabel xstyle={styles.heading}>Theme</BetterLabel>
      <div {...stylex.props(styles.options)}>
        <div {...stylex.props(styles.mode)}>
          <BetterLabel htmlFor="theme_mode" xstyle={styles.optionName}>
            Mode
          </BetterLabel>
          <Select
            id="theme_mode"
            onChange={(e) => {
              // oxlint-disable-next-line typescript/consistent-type-assertions
              const mode = e.target.value as ThemeMode
              updateTheme({ day: formState.day, night: formState.night, mode })
            }}
            value={formState.mode}
          >
            <option value="single">Single theme</option>
            <option value="sync_with_system">Sync with system</option>
          </Select>
        </div>

        {formState.mode === "single" && (
          <div {...stylex.props(styles.singleTheme)}>
            <ThemeList
              value={formState.day}
              onChange={(day) => {
                updateTheme({
                  day,
                  night: formState.night,
                  mode: formState.mode,
                })
              }}
            />
          </div>
        )}
        {formState.mode === "sync_with_system" && (
          <div {...stylex.props(styles.syncedThemes)}>
            <div {...stylex.props(styles.themeColumn)}>
              <BetterLabel>Day Theme</BetterLabel>

              <ThemeList
                value={formState.day}
                onChange={(day) => {
                  updateTheme({
                    day,
                    night: formState.night,
                    mode: formState.mode,
                  })
                }}
              />
            </div>
            <div {...stylex.props(styles.themeColumn)}>
              <BetterLabel>Night Theme</BetterLabel>

              <ThemeList
                value={formState.night}
                onChange={(night) => {
                  updateTheme({
                    day: formState.day,
                    night,
                    mode: formState.mode,
                  })
                }}
              />
            </div>
          </div>
        )}
      </div>
    </div>
  )
}
