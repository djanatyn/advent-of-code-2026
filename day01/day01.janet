(import spork/test)

(def example-file "example01.txt")
(def input-file "input01.txt")

(def top-n 3)
(def empty-entry {:id nil :frequency 0})

(defn rankings-table []
  (array/new-filled top-n empty-entry))

(defn increment-count
  "count an id occurrence"
  [counts id]
  (let [current-count (get counts id)
        updated-count (if (nil? current-count) 1 (+ 1 current-count))]
    (put counts id updated-count)))

(defn update-rankings
  "after collecting all id counts, update top-n rankings for each entry"
  [rankings new-entry update-condition]
  (var i 0)
  (while (> (length rankings) i)
    (let [entry (get rankings i)
          old-id (get entry :id)
          old-frequency (get entry :frequency)
          new-frequency (get new-entry :frequency)]
      (if (or (nil? old-id) (update-condition old-frequency new-frequency))
        # insertion index found
        (break)
        # continue searching for index
        (++ i))))
  (when (< i (length rankings)
    (array/insert rankings i new-entry)
    (array/pop rankings))))

(defn update-rankings-part-1 [rankings new-entry]
  (update-rankings rankings new-entry (fn [old new] (<= old new))))

(defn update-rankings-part-2 [rankings new-entry]
  (update-rankings rankings new-entry (fn [old new] (>= old new))))

(defn solve [filename update-rankings]
  (var counts @{})
  (var rankings (rankings-table))

  (loop [line :in (file/lines (file/open filename))]
    (increment-count counts (string/trim line)))
  (loop [[id frequency] :pairs counts]
    (update-rankings rankings {:id id :frequency frequency}))

  (product (map (fn [entry] (int/u64 (get entry :id))) rankings)))

(defn solve-part1 [filename]
  (solve filename update-rankings-part-1))

(defn solve-part2 [filename]
  (solve filename update-rankings-part-2))

(defn tests []
  (test/start-suite 0)
  (test/assert (= (solve-part1 example-file) (int/u64 186276)))
  (test/assert (= (solve-part2 example-file) (int/u64 193050)))
  (test/end-suite))

(defn main [args]
  (tests)
  (print (string/format "part 1: %d" (solve-part1 input-file)))
  (print (string/format "part 2: %d" (solve-part2 input-file))))
