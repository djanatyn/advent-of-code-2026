(import spork/test)

(def example-file "example01.txt")
(def input-file "input01.txt")

(defn solve-part01 [filename]
  (loop [line :in (file/lines (file/open filename))]
    (print line)))
(defn solve-part02 [filename]
  (loop [line :in (file/lines (file/open filename))]
    (print line)))

(defn tests []
  (test/start-suite 0)
  (test/assert (= (solve-part01 example-file) 186276))
  (test/assert (= (solve-part02 example-file) 193050))
  (test/end-suite))

(defn main [args]
  (tests)
  (print (string/format "part 1: %d" (solve-part01 input-file)))
  (print (string/format "part 1: %d" (solve-part01 input-file))))
